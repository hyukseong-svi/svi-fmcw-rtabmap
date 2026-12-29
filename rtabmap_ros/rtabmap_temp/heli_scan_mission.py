#!/usr/bin/env python
# FMCW UPDATES
'''
# FMCW UPDATES
Helicopter FMCW scan mission: everything except the flight path (flight_paths/fly_mission.py) in one file
(built on 1_px4_single_vehicle.py by Marcelo Jacinto, BSD-3-Clause)

What it does
    1. Starts Isaac Sim, loads the gunship scene, spawns the drone with PX4 and an ideal physics IMU
    2. After Play: plans N_SCANS scan points on a circle around the helicopter (centre height, facing it),
       writes them to IO_DIR/mission.json for fly_mission.py and marks them with magenta dots
# FMCW UPDATES
    3. Each time the drone has settled at a scan point: one gimbal sweep of the FMCW sensor from its true pose,
       streamed chunk by chunk over ROS 2 (/fmcw/points, /tf, /clock) and saved as CSV + pose JSON
    4. Publishes the IMU on /imu every physics step
    5. Saves the main viewport as video frames (make_video.py turns them into a real-time video)
    6. Closes itself after the last scan

Run
    Terminal 1:  pkill -f px4;  isaac_run heli_scan_mission.py          (set the viewport view, then press Play)
# FMCW UPDATES
    Terminal 2:  ros2 bag record -s mcap /fmcw/points /tf /clock /imu -o ~/doppler_slam/mission_io/heli_live_bag
    Terminal 3:  rviz2 -d ~/doppler_slam/fmcw_scan.rviz --ros-args -p use_sim_time:=true      (optional)
    Terminal 4:  after "Mission written ...":  cd ~/doppler_slam/flight_paths;  python fly_mission.py
'''

#Isaac Sim must start before any other Omniverse import
from isaacsim import SimulationApp
simulation_app = SimulationApp({"headless": False})

import os
import glob
import json
import numpy as np
import carb
import omni.usd
import omni.kit.app
import omni.timeline
import omni.physx
from pxr import Usd, UsdGeom
from scipy.spatial.transform import Rotation
from isaacsim.core.rendering_manager import ViewportManager

from pegasus.simulator.logic.backends.px4_mavlink_backend import PX4MavlinkBackend, PX4MavlinkBackendConfig
from pegasus.simulator.logic.vehicles.multirotor import Multirotor, MultirotorConfig
from pegasus.simulator.logic.interface.pegasus_interface import PegasusInterface
from dslam.simulator.params import DSLAM_ROBOTS, DSLAM_SIMULATION_ENVIRONMENTS

# FMCW UPDATES
from fmcw_lidar.fmcw import (C, get_lamda_range, Laser, InternalOpticalPath, Probe, PropagationMedium, RefractiveIndex,
                             Photodetector, AnalogDigitalConverter, FFTChip, Analyzer, System,
                             PolygonScanner, GimbalScanner, CompositeScanner)
from fmcw_lidar.common_objects import base_freq_calibration, base_power_calibration
from fmcw_lidar.isaac_sensor import IsaacScene
from fmcw_lidar.ros_io import ROSWriter

#======================
#settings
#files
IO_DIR = os.path.expanduser("~/doppler_slam/mission_io") #mission.json, snapshots, handshakes, video frames

#scene
HELI_PATH = "/World/layout/Gunship__2_" #helicopter prim
# FMCW UPDATES
DRONE_PATH = "/World/quadrotor" #left out of the FMCW scene so the beam doesn't hit the drone
DRONE_SPAWN = [0.0, 0.0, 0.07] #m, world (ENU)

#mission
N_SCANS = 24 #scan points around the helicopter
ORBIT_STEP_DEG = 15 #angle between scan points (24 x 15 = full circle)
CLEARANCE = 5.0 #m beyond the helicopter's longest horizontal half-length
SENSOR_OFFSET = (0.0, 0.0, 0.0) #sensor position on the drone, body frame (m, forward/left/up)
SENSOR_PITCH_DEG = [0.0] #sensor tilt per scan (cycled), positive = down
POS_TOL, VEL_TOL, YAW_TOL_DEG, SETTLE_S = 0.3, 0.15, 5.0, 1.0 #"settled at the scan point"

# FMCW UPDATES
#FMCW sensor
POLYGON_RATE, POLYGON_FOV = 200, 70 #facets/s, deg (sweeps about the sensor's up axis)
GIMBAL_RATE, GIMBAL_FOV = 1, 20 #swings/s, deg (sweeps about the sensor's left axis)
SCAN_TIME = 1/(2*GIMBAL_RATE) #one gimbal sweep, extreme to extreme
CHIRP_BW = 1e11 #Hz
CHIRP_PERIOD = 100e-6 #s
CHUNK_DT = 10e-3 #s per chunk (GPU memory; also one ROS message per chunk)
DT = 1e-9 #light sample time (s)
SNR_THRESHOLD = 50 #noise-only windows reach SNR ~20-30
PD_BANDWIDTH, ADC_RATE = 400e6, 1e9
# FMCW UPDATES
#farthest readable range: beat f = 2*R*S/c (fmcw.py analyze_channel, rearranged) must stay below the PD bandwidth & ADC Nyquist
R_MAX = min(PD_BANDWIDTH, ADC_RATE/2)*C/(2*CHIRP_BW/(CHIRP_PERIOD/2))

#IMU
IMU_PATH = DRONE_PATH + "/body/fmcw_imu" #on the drone body at the sensor mount (offset 0, body axes)

#video & display
RECORD = True #save the main viewport while the sim runs (make_video.py)
CAPTURE_EVERY = 2 #save every Nth frame
END_HOLD_FRAMES = 600 #frames to keep running after the last scan
CAMERA_AUTO = False #True: aim the viewport at the helicopter & scan points; False: keep the view you set
COLORS = [(1, 0, 0, 1), (0, 0.4, 1, 1), (0, 0.8, 0, 1), (1, 0.6, 0, 1)] #scan colours (cycled)
#======================

#======================
# FMCW UPDATES
#FMCW sensor
def build_system(position, orientation, velocity):
    '''Same components as SpeedIncrease.ipynb, with the probe at the given pose'''
    laser = Laser(position = position, orientation = orientation, freq_calibration = base_freq_calibration,
                  power_calibration = base_power_calibration, lamda = 1550e-9)
    path = InternalOpticalPath(ref_delay = 1e-10, probe_delay = 3e-10, split_pct = 0.9, split_loss = 0.05,
                               delay_to_PD = 1.5e-10, polarization_channels = True)
    probe = Probe(aperture_diameter = 10e-3, position = position, orientation = orientation, velocity = velocity, efficiency = 0.5)
    air = PropagationMedium(RefractiveIndex(n = 1.000277, k = 0))
    pd_ = Photodetector(responsivity = 0.8, bandwidth = PD_BANDWIDTH, NEP = 1e-12, transimpedance_gain = 18000)
    adc = AnalogDigitalConverter(sample_rate = ADC_RATE, resolution = 12, full_scale_range = 1.5)
    analyzer = Analyzer(laser = laser, medium = air, guard_fraction = 0.1, peak_method = "candan",
                        fft_window = 10e-6, snr_threshold = SNR_THRESHOLD)
    system = System(laser, probe, path, pd_, adc, FFTChip(), analyzer)
    lamda_low, lamda_high = get_lamda_range(CHIRP_BW, 1550e-9)
    system.set_waveform(lamda_low, lamda_high, period = CHIRP_PERIOD, start_time = 0, nonlinearity = 0)
    return system, air

def build_scanner(position, R):
    '''Gimbal + polygon at position; body axes (FLU) rotated into the world by R: beam forward, polygon about up, gimbal about left'''
    fwd, left, up = R @ [1, 0, 0], R @ [0, 1, 0], R @ [0, 0, 1]
    polygon = PolygonScanner(location = position, orientation = fwd, sweep_axis = up, scan_rate = POLYGON_RATE, FOV = POLYGON_FOV)
    gimbal = GimbalScanner(location = position, orientation = fwd, sweep_axis = left, scan_rate = GIMBAL_RATE, FOV = GIMBAL_FOV,
                           phase = np.pi/2, backlash = 0.5, endpoint_std = 0.1) #phase pi/2: start at one extreme
    return CompositeScanner(polygon, gimbal)

#======================
#drawing in the viewport
def _debug_draw():
    omni.kit.app.get_app().get_extension_manager().set_extension_enabled_immediate("isaacsim.util.debug_draw", True)
    from isaacsim.util.debug_draw import _debug_draw as dd
    return dd.acquire_debug_draw_interface()

def draw_points(xyz, color, mpu = 1.0, size = 5, max_points = 200_000):
    xyz = np.asarray(xyz, float)
    xyz = xyz[np.all(np.isfinite(xyz), axis = 1)]
    if len(xyz) > max_points:
        xyz = xyz[np.linspace(0, len(xyz) - 1, max_points).astype(int)]
    xyz = xyz/mpu #meters -> stage units
    _debug_draw().draw_points([tuple(p) for p in xyz], [color]*len(xyz), [size]*len(xyz))

def draw_probe(position, R, mpu = 1.0, length = 3.0):
    '''Yellow dot at the probe, white centre beam, cyan field-of-view corners'''
    p = np.asarray(position, float)
    h, v = np.radians(POLYGON_FOV/2), np.radians(GIMBAL_FOV/2)
    body = [(1, 0, 0)] + [(np.cos(a)*np.cos(b), np.sin(a), -np.sin(b)*np.cos(a)) for a in (-h, h) for b in (-v, v)]
    ends = [tuple((p + length*(R @ d)/np.linalg.norm(d))/mpu) for d in body]
    dd = _debug_draw()
    dd.draw_points([tuple(p/mpu)], [(1, 1, 0, 1)], [20])
    dd.draw_lines([tuple(p/mpu)]*5, ends, [(1, 1, 1, 1)] + [(0, 1, 1, 1)]*4, [3]*5)

#======================
#video frames
class FrameRecorder:
    '''Saves the main viewport to PNGs tagged with sim time (only while the sim advances, so scan pauses don't appear)'''
    def __init__(self):
        from omni.kit.viewport.utility import get_viewport_from_window_name, capture_viewport_to_file
        self._capture = capture_viewport_to_file
        self.viewport = get_viewport_from_window_name("Viewport")
        self.dir = os.path.join(IO_DIR, "frames")
        os.makedirs(self.dir, exist_ok = True)
        for f in os.listdir(self.dir):
            os.remove(os.path.join(self.dir, f))
        self.times = open(os.path.join(self.dir, "times.csv"), "w")
        self.n_updates, self.n_frames = 0, 0

    def capture(self, sim_time):
        self.n_updates += 1
        if self.n_updates % CAPTURE_EVERY:
            return
        self._capture(self.viewport, os.path.join(self.dir, f"frame_{self.n_frames:06d}.png"))
        self.times.write(f"{self.n_frames},{sim_time}\n")
        self.n_frames += 1

    def close(self):
        for _ in range(10): #let the last captures finish writing
            simulation_app.update()
        self.times.close()
        print(f"{self.n_frames} frames saved to {self.dir}; run make_video.py")

#======================
#mission
def _wrap(a):
    return (a + np.pi) % (2*np.pi) - np.pi

class SnapshotMission:
    def __init__(self):
        self.ready = False #planned (after the first steps of Play)
        self.done = False
        self.i = 0 #next scan point
        self.t_ok = None #sim time the drone first counted as settled
        self.n_steps = 0
        self.ros = None #ROSWriter, created in _setup

    #---------------- planning (once, after Play)
    def _setup(self, spawn_position):
        self.stage = omni.usd.get_context().get_stage()
        self.mpu = UsdGeom.GetStageMetersPerUnit(self.stage)
        center, axes, half = self._heli_box()

        #scan circle: start at the middle of a long side, radius clears the longest horizontal half-length
        horiz = [k for k in range(3) if abs(axes[k][2]) < 0.7] #local axes lying roughly flat
        short_k = min(horiz, key = lambda k: half[k])
        side = axes[short_k]*[1, 1, 0]
        side = side/np.linalg.norm(side)
        radius = max(half[k] for k in horiz) + CLEARANCE
        print(f"Helicopter centre {np.round(center, 2)}, half-extents {np.round(half, 2)} m, scan radius {radius:.1f} m")
        if radius > 0.8*R_MAX:
            print(f"WARNING: scan radius {radius:.1f} m is close to the sensor's max range ({R_MAX:.1f} m)")
        self.center = center

        self.waypoints = [] #(position, ENU yaw facing the centre)
        for deg in np.arange(N_SCANS)*ORBIT_STEP_DEG:
            a = np.radians(deg)
            d = np.array([np.cos(a)*side[0] - np.sin(a)*side[1], np.sin(a)*side[0] + np.cos(a)*side[1], 0.0])
            self.waypoints.append((center + radius*d, np.arctan2(-d[1], -d[0])))

        #mission file for fly_mission.py (positions relative to the spawn point, PX4 yaw convention)
        os.makedirs(IO_DIR, exist_ok = True)
        for f in glob.glob(os.path.join(IO_DIR, "snap_*.done")):
            os.remove(f)
        spawn = np.asarray(spawn_position, float)
        mission = {"waypoints": [{"enu_rel_spawn": (p - spawn).tolist(), "yaw_ned_deg": float(90 - np.degrees(yaw))}
                                 for p, yaw in self.waypoints]} #NED yaw: 0 = north, clockwise
        with open(os.path.join(IO_DIR, "mission.json"), "w") as f:
            json.dump(mission, f, indent = 2)

        draw_points([p for p, _ in self.waypoints], (1, 0, 1, 1), self.mpu, size = 15) #magenta scan points
# FMCW UPDATES
        self.scene = IsaacScene(self.stage, root = "/World", exclude = [DRONE_PATH], max_range = R_MAX)
        self.ros = ROSWriter(mode = "live") #/fmcw/points, /tf, /clock, /imu
        print(f"Mission written to {IO_DIR}/mission.json ({N_SCANS} scans); start fly_mission.py now")
        self.ready = True

    def _heli_box(self):
        '''Centre, unit local axes & half-extents (m) of the helicopter's bounding box'''
        prim = self.stage.GetPrimAtPath(HELI_PATH)
        if not prim.IsValid():
            raise SystemExit(f"HELI_PATH {HELI_PATH!r} not found in the stage")
        cache = UsdGeom.BBoxCache(Usd.TimeCode.Default(), [UsdGeom.Tokens.default_, UsdGeom.Tokens.render])
        bound = cache.ComputeWorldBound(prim)
        box, M = bound.GetBox(), np.array(bound.GetMatrix(), float) #box in the prim's frame; USD row vectors: p_world = p @ M
        lo, hi = np.array(box.GetMin(), float), np.array(box.GetMax(), float)
        center = (np.r_[(lo + hi)/2, 1] @ M)[:3]*self.mpu
        axes, half = [], []
        for k in range(3):
            axis = M[k, :3] #local axis k in the world (includes scale)
            half.append((hi[k] - lo[k])/2*np.linalg.norm(axis)*self.mpu)
            axes.append(axis/np.linalg.norm(axis))
        return center, np.array(axes), np.array(half)

    #---------------- every frame
    def step(self, state, t):
        '''state: Pegasus vehicle state; t: sim time (s). Returns True after the last scan'''
        if self.done:
            return True
        self.n_steps += 1
        if not self.ready:
            if self.n_steps >= 10: #let the state fill in first
                self._setup(state.position)
            return False

        p_wp, yaw_wp = self.waypoints[self.i]
        p = np.asarray(state.position, float)
        v = np.asarray(state.linear_velocity, float)
        R = Rotation.from_quat(state.attitude).as_matrix() #body (FLU) -> world (ENU); Pegasus quats are [x, y, z, w]
        yaw = np.arctan2(R[1, 0], R[0, 0])
        settled = (np.linalg.norm(p - p_wp) < POS_TOL and np.linalg.norm(v) < VEL_TOL
                   and abs(np.degrees(_wrap(yaw - yaw_wp))) < YAW_TOL_DEG)
        if not settled:
            self.t_ok = None
            return False
        if self.t_ok is None:
            self.t_ok = t
        if t - self.t_ok < SETTLE_S:
            return False

        self._snapshot(p, R, v, t)
        open(os.path.join(IO_DIR, f"snap_{self.i}.done"), "w").close() #tell fly_mission.py to move on
        self.i += 1
        self.done = self.i == len(self.waypoints)
        return self.done

    #---------------- one scan
    def _snapshot(self, p, R_body, v, t):
        sensor_pos = p + R_body @ np.asarray(SENSOR_OFFSET, float)
        pitch = SENSOR_PITCH_DEG[self.i % len(SENSOR_PITCH_DEG)]
        R = R_body @ Rotation.from_euler("y", pitch, degrees = True).as_matrix() #sensor -> world (mount tilt)
        print(f"\nScan {self.i + 1}/{len(self.waypoints)} at {np.round(sensor_pos, 2)} (sim t = {t:.2f} s), {SCAN_TIME:.2f} s sweep ...")

        system, air = build_system(position = sensor_pos, orientation = R @ [1, 0, 0], velocity = v)
        scanner = build_scanner(sensor_pos, R)
        self.ros.set_pose(sensor_pos, R, t)
        points = system.run_chunked(self.scene, air, 0.0, SCAN_TIME, DT, scanner, CHUNK_DT, CHIRP_PERIOD,
                                    merge_channels = True, on_chunk = self.ros.write_chunk) #each chunk goes out over ROS as it's done

        name = os.path.join(IO_DIR, f"snapshot_{self.i + 1}")
        points.to_csv(name + "_points.csv", index = False)
        with open(name + "_pose.json", "w") as f: #ground-truth pose of the sensor during the scan
            json.dump({"sim_time_s": float(t), "sensor_position_m": sensor_pos.tolist(),
                       "sensor_quat_xyzw": Rotation.from_matrix(R).as_quat().tolist(),
                       "drone_position_m": p.tolist(), "drone_quat_xyzw": Rotation.from_matrix(R_body).as_quat().tolist(),
                       "drone_velocity_mps": v.tolist(), "sensor_offset_body_m": list(SENSOR_OFFSET),
                       "sensor_pitch_deg": float(pitch)}, f, indent = 2)
        print(f"{len(points):,} points saved to {name}_points.csv")

        draw_points(points[["x (m)", "y (m)", "z (m)"]].to_numpy(), COLORS[self.i % len(COLORS)], self.mpu)
        draw_probe(sensor_pos, R, self.mpu)

#======================
#app
class PegasusApp:
    def __init__(self):
        self.timeline = omni.timeline.get_timeline_interface()
        self.pg = PegasusInterface()
        self.pg.initialize_world()
        self.pg.load_environment(DSLAM_SIMULATION_ENVIRONMENTS["gunship_test"])

# FMCW UPDATES
        #drone with PX4 (the FMCW sensor is simulated by SnapshotMission; no camera or RTX lidar)
        config_multirotor = MultirotorConfig()
        mavlink_config = PX4MavlinkBackendConfig({
            "vehicle_id": 0,
            "px4_autolaunch": True,
            "px4_dir": self.pg.px4_path,
            "px4_vehicle_model": self.pg.px4_default_airframe,
        })
        config_multirotor.backends = [PX4MavlinkBackend(mavlink_config)]
        self.vehicle = Multirotor(DRONE_PATH, DSLAM_ROBOTS["iris"], 0, DRONE_SPAWN,
                                  Rotation.from_euler("XYZ", [0.0, 0.0, 0.0], degrees = True).as_quat(),
                                  config = config_multirotor)

        #ideal physics IMU on the drone body at the sensor mount; no smoothing
        from isaacsim.sensors.experimental.physics import IMU, IMUSensor
        self.imu = IMUSensor(IMU.create(IMU_PATH, linear_acceleration_filter_size = 1, angular_velocity_filter_size = 1))
        self.stop_sim = False

    def _start_imu(self, mission):
        '''Publish the IMU on /imu every physics step, once the mission's ROSWriter exists'''
        self._last_imu_step = None
        self._imu_prints = 0
        def on_physics_step(dt):
            if mission.ros is None:
                return
            d = self.imu.get_data(read_gravity = True)
            if d["physics_step"] == self._last_imu_step: #already published this step
                return
            self._last_imu_step = d["physics_step"]
            mission.ros.write_imu(float(d["time"]), d["angular_velocity"], d["linear_acceleration"]) #frame: base_link
            if self._imu_prints < 3: #check the first samples
                print("IMU", d, "timeline t =", self.timeline.get_current_time())
                self._imu_prints += 1
        self._imu_sub = omni.physx.get_physx_interface().subscribe_physics_step_events(on_physics_step)

    def _aim_camera(self, mission):
        '''Optional: point the viewport at the helicopter & scan points'''
        wps = np.array([p for p, _ in mission.waypoints])
        target = (mission.center + wps.mean(axis = 0))/2
        eye = target + np.array([0.0, -1.0, 0.5])*1.5*np.linalg.norm(wps - target, axis = 1).max()
        ViewportManager.set_camera_view("/OmniverseKit_Persp", eye = eye.tolist(), target = target.tolist())

    def run(self):
        simulation_app.update()
        mission = SnapshotMission()
        self._start_imu(mission)
        recorder = None
        hold = None #frames left to show the result after the last scan
        while simulation_app.is_running() and not self.stop_sim:
            simulation_app.update()
            if not self.timeline.is_playing():
                continue
            t = self.timeline.get_current_time()
            was_ready = mission.ready
            if hold is None and mission.step(self.vehicle.state, t):
                hold = END_HOLD_FRAMES
            if mission.ready and not was_ready: #just planned: aim the camera (optional) & start recording
                if CAMERA_AUTO:
                    self._aim_camera(mission)
                if RECORD:
                    simulation_app.update()
                    recorder = FrameRecorder()
            if recorder is not None:
                recorder.capture(t)
            if hold is not None:
                hold -= 1
                if hold <= 0:
                    break

        if recorder is not None:
            recorder.close()
        self._imu_sub = None #stop the IMU callback
        if mission.ros is not None:
            mission.ros.close()
        carb.log_warn("Helicopter scan mission finished; closing.")
        self.timeline.stop()
        simulation_app.close()

if __name__ == "__main__":
    PegasusApp().run()
