# FMCW UPDATES
'''
Python classes for FMCW doppler laser system

Pat LaChapelle
10/20/2026 - 
'''

from __future__ import annotations #use lazy imports like in py 3.14

import numpy as np
import pandas as pd
from scipy.integrate import cumulative_trapezoid
from scipy.signal import butter, lfilter, lfilter_zi
from scipy.interpolate import PchipInterpolator
from cupyx.scipy.interpolate import PchipInterpolator as GpuPchipInterpolator
from cupyx.scipy.signal import lfilter as gpu_lfilter, lfilter_zi as gpu_lfilter_zi
from matplotlib import pyplot as plt
from mpl_toolkits.mplot3d.art3d import Poly3DCollection
import cupy as cp

xp = cp #choose whether to use numpy or cupy

#================
#constants

C = 299792458 #speed of light in m/s
Q = 1.602176634e-19 #elementary charge of an electron (C)
#================

#================
#functons

def get_lamda_range(bandwidth, carrier):
    """
    Given a bandwidth & carrier, this function returns lamda_low and lamda_high
    """
    num1 = -2*C
    num2 = np.sqrt(4*C**2 + 4*(bandwidth**2)*(carrier**2))
    den = 2*bandwidth
    delta_lamda = (num1 + num2)/den
    return (carrier - delta_lamda), (carrier + delta_lamda)

def normalize_vectors(vectors):
    #given an iterable set of vectors, return the normalized version of each vector
    return [vector/xp.linalg.norm(vector) for vector in vectors]

def polarization_overlap(wave1, wave2, times):
    '''
    helper function to get overlapping polarization for light interference
    useful for interfering light waves with time-varying polarizations
    '''
    P1 = xp.atleast_2d(xp.asarray(wave1.polarization, dtype = complex)); P1 = P1/xp.linalg.norm(P1, axis = 1, keepdims = True)
    P2 = xp.atleast_2d(xp.asarray(wave2.polarization, dtype = complex)); P2 = P2/xp.linalg.norm(P2, axis = 1, keepdims = True)
    i1, i2 = wave1.polarization_index(times), wave2.polarization_index(times)
    if P1.shape[0]*P2.shape[0] <= 1_000_000: #small: table of every piece pair
        return (P1.conj() @ P2.T)[i1, i2]
    return xp.sum(P1.conj()[i1]*P2[i2], axis = 1) #large: per sample

def interfere_light(wave1:LightWave, wave2, power_only:bool=True):
    '''
    Given 2 light waves, this function interferes the 2 and returns the interfered wave
        This function assumed the polarization of the two waves is identical and returns the final wave as having the same polarization as the first
        We also assume the light waves share the same position and orientation
    *IMPORTANT POINT: This function does not currently account for the diameter of the interfered beams and returns a beam with None as the diameter 
    on 11/23/2026, I changed this to accept a list of inputs, so that we can take in the multiple layers returned with the scanning logic
    '''
    #0. Handle the input for wave2 (list of several light waves vs a single light wave)
    waves2 = wave2 if isinstance(wave2, list) else [wave2]

    #1. get a common time array between the two waves
    shared_start = max([wave1.time.min()] + [w.time.min() for w in waves2])
    shared_end = min([wave1.time.max()] + [w.time.max() for w in waves2])
    mask = (wave1.time >= shared_start) & (wave1.time <= shared_end)
    shared_time = wave1.time[mask]

    #2. Get power and phase of each wave on the shared time grid
    power1 = wave1.power[mask] #get wave 1 powers @ the shared times
    phase1 = wave1.phase[mask] #get wave 1 phases @ the shared times

    #3. Account for different polarizations between the two interfered waves
    power, field = power1, xp.sqrt(power1).astype(complex)
    for w in waves2: #for each wave whose total represents the second wave:
        power2 = xp.interp(shared_time, w.time, w.power) #interpolate wave 2 power onto shared time grid
        phase2 = xp.interp(shared_time, w.time, w.phase) #do same for phase
        phase2 = phase2 + 2*np.pi*(C/w.lamda - C/wave1.lamda)*shared_time #handle the case where the two waves have different carriers
        if wave1.polarization_times is None and w.polarization_times is None: #both single: one number, as before
            J1 = np.asarray(wave1.polarization, dtype = complex); J1 = J1/np.linalg.norm(J1)
            J2 = np.asarray(w.polarization, dtype = complex); J2 = J2/np.linalg.norm(J2)
            overlap = complex(np.vdot(J1, J2))
            overlap_mag, overlap_phase = abs(overlap), float(np.angle(overlap))
            mismatch = overlap_mag < 1 - 1e-9
        else: #pieces: one overlap per sample
            overlap = polarization_overlap(wave1, w, shared_time)
            overlap_mag, overlap_phase = xp.abs(overlap), xp.angle(overlap)
            mismatch = bool(xp.any(overlap_mag < 1 - 1e-9))
        if power_only:
            power = power + power2 + 2*overlap_mag*xp.sqrt(power1*power2)*xp.cos(phase2 - phase1 + overlap_phase)
        else:
            if overlap_mag < 1 - 1e-9:
                raise ValueError("Full-field interference requires matching polarizations; use power_only = True or split with a PBS first")
            field = field + xp.sqrt(power2)*xp.exp(1j*(phase2 - phase1 + overlap_phase))

    #4. Final power & phase (after the loop)
    if power_only:
        phase = phase1
    else:
        power = xp.abs(field)**2
        phase = phase1 + xp.unwrap(xp.angle(field))
    return LightWave(lamda = wave1.lamda, time = shared_time, power = power, phase = phase, polarization = wave1.polarization,
                     position = wave1.position, orientation = wave1.orientation, polarization_times = wave1.polarization_times)

def orthogonal_jones(jones_vector):
    '''
    Getting the orthogonal Jones vector; necessary for getting perpindicular component during polarization change
    J is the vector orthogonal to the jones vector
    '''
    jones_vector = np.asarray(jones_vector, dtype = complex)
    return np.array([-np.conj(jones_vector[1]), np.conj(jones_vector[0])])

#================
#classes
class RefractiveIndex:
    def __init__(self, n, k):
        '''
        n: the real part of the refractive (Snell's law)
        k: the imaginary part (extinction coeffecient)
        '''
        self.n = n
        self.k = k

class PropagationMedium:
    '''
    class for holding a material through which the laser propagates
    different from Material because we are propagating, not reflecting
    '''
    def __init__(self, refractive_index:RefractiveIndex):
        self.refractive_index = refractive_index

class LightWave:
    '''
    Class for holding lightwave data that can be manipulated by optics
    This class uses the electromagnetic representation of the light
    '''
    def __init__(self, lamda, time, power, phase, polarization, position, orientation, beam_diameter:float=None, polarization_times=None):
        '''
        origin is a vector giving the source of the light in free space
        direction is a 3D vector giving the direction of the ray in free space
        beam diameter is the diameter of the beam. Defaults to None for the case of non-laser light to keep light wave class general
            used for power adjustment in coherent LiDAR from Piggott
        polarization should be given as a 2x1 array
                polarization: one Jones vector (2,), or M pieces (M, 2) for polarization that changes with time
        polarization_times: (M,) start time of each piece (s), increasing; None for a single vector
        '''
        self.lamda = lamda #the wavelength of the laser in nm
        self.time = time #time array for the light wave in s
        self.power = power #power of the light wave as a function of time (array)
        self.phase = phase #phase of the wave relative to the carrier wrt time
        self.polarization = polarization #(2,) single vector, or (M, 2) pieces
        self.polarization_times = None if polarization_times is None else xp.asarray(polarization_times, float) #(M,) start of each piece
        if self.polarization_times is not None and len(self.polarization_times) != len(polarization):
            raise Exception("polarization_times must have one entry per polarization piece")
        self.position = position #the starting position of the light wave (the source from which it emanates)
        self.orientation = orientation
        self.beam_diameter = beam_diameter

    def polarization_index(self, times):
        '''
        Index of the polarization piece in effect at each time (N,)
        A time exactly on a piece start belongs to the new piece; times before the first piece use the first
        '''
        times = xp.asarray(times, float)
        if self.polarization_times is None:
            return xp.zeros(times.shape, dtype = int) #single vector: everything is piece 0
        idx = xp.searchsorted(self.polarization_times, times, side = "right") - 1
        return xp.clip(idx, 0, len(self.polarization_times) - 1)

    def polarization_at(self, times):
        '''
        Jones vector in effect at each time, shape (N, 2)
        '''
        times = xp.asarray(times, float)
        if self.polarization_times is None:
            return xp.broadcast_to(xp.asarray(self.polarization, complex), times.shape + (2,)) #no copy
        return xp.asarray(self.polarization, complex)[self.polarization_index(times)]

    def get_instanteneous_wavelengths(self):
        '''
        Get wavelength as a function of time for the waveform

        - phase relative to carrier is known and given in radians
        - derivative of phase wrt carrier is the same as derivative of phase, since the carrier is unchanging
        - gradient of phase is change in radians wrt time
        - gradient of phase divided by 2pi (radians per full cycle) gives change in cycle wrt time (frequency)
        - c/lambda gives the wavelength
        '''
        phase_derivative = np.gradient(self.phase, self.time) #take time derivative of the phase wrt carrier
        frequency_offsets = phase_derivative/(2*np.pi) #get frequency offsets wrt carrier
        frequencies = C/self.lamda + frequency_offsets #get true frequencies from offsets
        return C/frequencies #true wavelengths are the speed of light divided by true frequencies
    
    def get_electric_field(self, start_time, end_time, points_per_cycle:int=40):
        '''
        Get the osciallating electric field of the light wave w/in the time bounds
        points_per_cycle is # of points per cycle
            40 is a good # for a smooth visual curve
        '''
        #ensure the time boundaries are valid
        if start_time < self.time.min() or end_time > self.time.max(): #ensure start and end times are valid
            raise Exception("Start and end times must be within the time of the wave")
        if start_time >= end_time:
            raise Exception("Start time must be before end time")
        
        #build light wave from saved components
        carrier_frequency = C/self.lamda #get the carrier frequency of the oscillations
        num_cycles = (end_time - start_time)*carrier_frequency # get # of cycles in the specified time window
        num_points = int(num_cycles*points_per_cycle) #get total # of points for sufficient resolution of light wave
        if num_points >= 1e+7: #raise exception if there are > 10M points
            raise Exception("Too many points")
        field_times = xp.linspace(start_time, end_time, num_points) #create new time array w/ appropriate resolution for the field
        powers = xp.interp(field_times, self.time, self.power) #map the power onto the fine resolution time grid
        relative_phases = xp.interp(field_times, self.time, self.phase) #get relative phases on fine resolution grid
        total_phases = 2*xp.pi*xp.mod(carrier_frequency*field_times, 1) + relative_phases #get absolute phase on fine time grad
        field = xp.sqrt(powers)*xp.cos(total_phases) #pull the electric field from powers and phases
        return field_times, field

    def plot_ray(self, ax, color:str="red", length:float=0.05, thickness:float=1.0, alpha:float = 1.0, linestyle:str="-", label:str=None):
        '''
        given a 3D axis, this function plots the ray onto the axis
        '''
        ax.quiver(self.position[0], self.position[1], self.position[2], #base positions of arrow
                  self.orientation[0], self.orientation[1], self.orientation[2], #base directions
                  color = color, length = length, arrow_length_ratio = 0.1, normalize = True, alpha = alpha, linewidth = thickness, linestyle = linestyle, label = label)
    
    def propagate(self, medium:PropagationMedium, point):
        '''
        This adjusts the light wave for propagation through free space
        medium: the medium through which to propagate the wave
        point: the point to which we want to propagate the light
        '''
        distance = np.linalg.norm(point - self.position)
        #update time
        delay = medium.refractive_index.n*distance/C #the delay it takes to propage the distance through the medium
        new_time = self.time + delay #shift time by the delay
        new_pol_times = None if self.polarization_times is None else self.polarization_times + delay #pieces move with the samples
        #update phase
        phase_shift = 2*np.pi*medium.refractive_index.n*distance/self.lamda #adjust the phase. I need to work out all this math in the ppt
        new_phase = self.phase - phase_shift

        #return the propagated wave
        return LightWave(lamda = self.lamda, time = new_time, power = self.power, phase = new_phase, polarization = self.polarization, position = point, orientation = self.orientation, beam_diameter = self.beam_diameter, polarization_times = new_pol_times)

    def split(self, pct:float=0.5, loss:float=0):
        '''
        Splits the signal into two different light waves
        pct dictates how much of the signal goes to the first wave (ie pct = 0.5 is evenly split, pct = 1 will give an empty wave for the second returned wave)
        loss is the total loss of the splitting system
        two light waves are returned on output
        '''
        for item, name in zip([loss, pct], ["loss", "pct"]): #handle invalid arguments
            if not 0 <= item <= 1:
                raise Exception(f"{name} must be between 0 and 1")
        
        loss_power_attenuation = 1 - loss
        wave1_power_attenuation = loss_power_attenuation*pct
        wave2_power_attenuation = loss_power_attenuation*(1 - pct)
        wave1 = LightWave(lamda = self.lamda, time = self.time, power = self.power*wave1_power_attenuation, phase = self.phase, polarization = self.polarization, position = self.position, orientation = self.orientation, beam_diameter = self.beam_diameter, polarization_times = self.polarization_times)
        wave2 = LightWave(lamda = self.lamda, time = self.time, power = self.power*wave2_power_attenuation, phase = self.phase, polarization = self.polarization, position = self.position, orientation = self.orientation, beam_diameter = self.beam_diameter, polarization_times = self.polarization_times)
        return wave1, wave2

    def delay(self, time_delay):
        '''
        Adds a delay (should be in s).
        Mainly for internal circuit where we don't have a spatial position and therefore cannot use propagate()
        '''
        new_time = self.time + time_delay #delay the time
        new_pol_times = None if self.polarization_times is None else self.polarization_times + time_delay #update the polarization times
        new_phase = self.phase - 2*np.pi*(C/self.lamda)*time_delay #new phase is the original phase minus the # of radians that have passed. Carrier kept advanving during delay wrt initial light, but phase of returned wave should be the same as the original
        return LightWave(lamda = self.lamda, time = new_time, power = self.power, phase = new_phase, polarization = self.polarization, position = self.position, orientation = self.orientation, beam_diameter = self.beam_diameter, polarization_times = new_pol_times)

    def rotate_polarization(self, angle):
        '''
        Given an angle in degrees, this returns the same light wave w/ polarization rotated by the specified aniybt
        '''
        theta = np.radians(angle) #convert angle to radians
        R = np.array([[np.cos(theta), -np.sin(theta)], [np.sin(theta), np.cos(theta)]]) #get the rotation matrix
        pol = self.polarization
        lib = np if isinstance(pol, (list, tuple, np.ndarray)) else xp #keep the array on the device it came from
        J = lib.asarray(pol, dtype = complex) @ lib.asarray(R.T) #(2,) or (M, 2): rotates every piece
        return LightWave(lamda = self.lamda, time = self.time, power = self.power, phase = self.phase, polarization = J,
                         position = self.position, orientation = self.orientation, beam_diameter = self.beam_diameter,
                         polarization_times = self.polarization_times)
class Calibration:
    '''
    Calibration for the laser
    there are curves mapping tuning and drive voltages to optical frequency and power, respectively
    '''
    def __init__(self, inputs, outputs, name: str, input_label="Voltage (V)", output_label="Output"):
        order = np.argsort(inputs)                               # ascending inputs for interpolation
        self.inputs = np.asarray(inputs, float)[order]
        self.outputs = np.asarray(outputs, float)[order]
        self.name = name
        self.input_label = input_label
        self.output_label = output_label
        self.create_functions() #build the interpolation function which make this class useful

    def create_functions(self):
        interpolator  = PchipInterpolator if xp == np else GpuPchipInterpolator
        self._interp = interpolator(self.inputs, self.outputs, extrapolate=False) #Pchip interpolator to capture nonlinear behavior
        # build the inverse only if the calibration is one-to-one (monotonic)
        diffs = np.diff(self.outputs)
        if np.all(diffs > 0):            # strictly increasing: invert directly
            self._interp_inverse = interpolator(self.outputs, self.inputs, extrapolate=False)
        elif np.all(diffs < 0):          # strictly decreasing: flip so x increases
            self._interp_inverse = interpolator(self.outputs[::-1], self.inputs[::-1], extrapolate=False)
        else:                            # not one-to-one: no inverse exists
            self._interp_inverse = None

    def lookup(self, x):
        '''Output at each input value; error outside the calibrated range.'''
        x = xp.asarray(x, float)
        if x.min() < self.inputs[0] or x.max() > self.inputs[-1]:
            raise ValueError(f"{self.name}: input outside the calibrated range")
        return self._interp(x)
    
    def inverted_lookup(self, y):
        '''Gets the input for an associated output value'''
        if type(self._interp_inverse) == type(None):
            raise Exception("Function is not strictly increasing or decreasing so the inverse cannot exist.")
        y = xp.asarray(y, float)
        if y.min() < self.outputs.min() or y.max() > self.outputs.max():
            raise ValueError(f"{self.name}: output outside the calibrated range")
        return self._interp_inverse(y)

    def show(self, ax = None):
        if type(ax) == type(None):
            plt.plot(self.inputs, self.outputs, "o-", ms = 3, label = "Frequency")
            plt.xlabel(self.input_label)
            plt.ylabel(self.output_label)
            plt.title(f"Calibration: {self.name}")
            plt.show()
        else:
            ax.plot(self.inputs, self.outputs, "o-", ms = 3, label = "Frequency")

class Laser:
    '''
    MEMS-VCSEL laser that drives the system
    '''
    def __init__(self, position, orientation, freq_calibration:Calibration, power_calibration:Calibration, polarization=(1, 0), lamda:int=1550e-9):
        self.freq_calibration = freq_calibration
        self.power_calibration = power_calibration
        self.polarization = polarization #defaults to vertically polarized light
        self.position = np.asarray(position, float) #the position of the light source
        self.orientation = np.asarray(orientation, float) #the orientation of the light source (which way is it pointing?)
        self.lamda = lamda
        self.triangle_set = False

    def get_waveform(self, time, tuning_voltage, drive_voltage):
        '''
        given voltages as a function of time, return the light wave
        We make the initial approximation that light is horizontally polarized wrt the sensor
        '''
        freq = self.freq_calibration.lookup(tuning_voltage)
        carrier_freq = np.mean(freq) if type(self.lamda) == type(None) else C/self.lamda
        chirp = freq - carrier_freq

        #convert the chirp to phase
        #phase = 2*np.pi*cumulative_trapezoid(chirp, time, initial = 0)
        #faster integration that is numpy/cupy agnostic
        steps = (chirp[1:] + chirp[:-1])*xp.diff(time)/2
        phase = 2*np.pi*xp.concatenate([xp.zeros(1), xp.cumsum(steps)])

        power = self.power_calibration.lookup(drive_voltage)

        pol = np.asarray(self.polarization, complex)
        pol = pol/np.linalg.norm(pol) #normalize the polarization vector
        #removed to make polarization a 2x1 array
        #pol = np.tile(pol[:, None], (1, time.size)) #make polarization vector unchanging & the same length as time

        lamda = C/carrier_freq

        #return the emitted light
        #we set the beam diameter to None, we will only set the beam diameter of the system when the light exits the probe
        return LightWave(lamda = lamda, time = time, power = power, phase = phase, polarization = pol, position = self.position, orientation = self.orientation, beam_diameter = None)

    def set_triangle_chirp(self, lamda_low, lamda_high, period, start_time, nonlinearity:float = 0):
        '''
        Sets params for the triangle wave so it can be continuously generated
        '''
        self.freq_low = C/lamda_high #get the min freq of the wave from the largest wavelength
        self.freq_high = C/lamda_low #get the max freq from the shortest wavelength
        self.period = period
        self.start_time = start_time
        self.nonlinearity = nonlinearity/4
        if -1 < nonlinearity < 1 == False:
            raise Exception("Nonlinearity must be between +/- 1")
        self.triangle_set = True

    def generate_triangle_wave(self, start_time:float, end_time:float, dt:float, drive_voltage = None, generation_type:str="periodic"):
        valid_generation_types = ["full", "periodic"]
        if generation_type.lower() not in valid_generation_types:
            raise Exception(f"{generation_type} is an invalid generation type")
        if generation_type == "full":
            return self.generate_full_triangle_wave(start_time, end_time, dt, drive_voltage)
        elif generation_type == "periodic":
            return self.generate_periodic_triangle_wave(start_time, end_time, dt, drive_voltage)

    def generate_full_triangle_wave(self, start_time:float, end_time:float, dt:float, drive_voltage = None):
        '''
        generates the triangle wave
        slower method, for generating everything at once
        '''
        #1. construct a time array from start, end & dt
        n_points = int(round((end_time - start_time)/dt))
        time = start_time + np.arange(n_points)*dt

        #1. catching errors & initializing
        if self.triangle_set == False:
            raise Exception("Triangle wave not set")
        if type(drive_voltage) == type(None): #if no drive voltage is specified, just set it to the max
            max_power_voltage = self.power_calibration.inputs[np.argmax(self.power_calibration.outputs)]
            drive_voltage = max_power_voltage*np.ones(len(time))

        #2. Build the triangle wave
        #old, slower version using scipy sawtooth
        #tri = sawtooth(2*np.pi*(time - self.start_time)/self.period, width = 0.5) #get triangle from sawtooth function
        
        #new, faster version:
        frac = ((time - self.start_time)/self.period) % 1      #position within the current period, 0 -> 1
        tri = 1 - 4*np.abs(frac - 0.5)     
        freq = self.freq_low + (self.freq_high - self.freq_low)*(tri + 1)/2 #build the frequency wave

        #3. Add in the nonlinearity
        u = (tri + 1)/2 #reset range from +/- 1 to be between from 0 and 1
        bandwidth = self.freq_high - self.freq_low #get bandwidth of the system
        freq = freq + self.nonlinearity*bandwidth*4*u*(1 - u) #add a parabolic curve into the data
        freq = xp.clip(freq, self.freq_low, self.freq_high) #cut off any relatively infinite or infinitesimal nonlinearities from the triangle wave

        #4. Get modulating voltage inputs from frequency and generate the light wave
        tuning_voltage = self.freq_calibration.inverted_lookup(freq)
        return self.get_waveform(time, tuning_voltage, drive_voltage)

    def generate_periodic_triangle_wave(self, start_time:float, end_time:float, dt:float, drive_voltage = None):
        '''
        Generates a single triangle wave for the first period only, then copies this over to the subsequent periods
        '''
        if self.triangle_set == False:
            raise Exception("Triangle wave not set")
        dt = self.adjust_dt(dt)
        n_points = int(round((end_time - start_time)/dt))
        time = start_time + xp.arange(n_points)*dt
        samples_per_period = int(round(self.period/dt))

        t_one = time[:samples_per_period]
        frac = ((t_one - self.start_time)/self.period) % 1
        tri = 1 - 4*xp.abs(frac - 0.5)
        u = (tri + 1)/2
        bandwidth = self.freq_high - self.freq_low
        freq_one = self.freq_low + bandwidth*u
        freq_one = freq_one + self.nonlinearity*bandwidth*4*u*(1 - u)
        freq_one = xp.clip(freq_one, self.freq_low, self.freq_high)
        freq_one = self.freq_calibration.lookup(self.freq_calibration.inverted_lookup(freq_one))

        n_periods = int(xp.ceil(n_points/samples_per_period))
        freq = xp.tile(freq_one, n_periods)[:n_points]

        carrier_freq = xp.mean(freq) if self.lamda is None else C/self.lamda
        #phase = 2*np.pi*cumulative_trapezoid(freq - carrier_freq, time, initial = 0) #old, with numpy
        #new phase w/ cupy integration
        steps = (freq[1:] + freq[:-1] - 2*carrier_freq)*(dt/2)
        phase = 2*np.pi*xp.concatenate([xp.zeros(1), xp.cumsum(steps)])

        if drive_voltage is None:
            power = xp.full(n_points, self.power_calibration.outputs.max())
        else:
            power = self.power_calibration.lookup(drive_voltage)

        pol = np.asarray(self.polarization, complex)
        pol = pol/np.linalg.norm(pol)

        return LightWave(lamda = C/carrier_freq, time = time, power = power, phase = phase, polarization = pol, position = self.position, orientation = self.orientation, beam_diameter = None)
    
    def adjust_dt(self, dt):
        '''
        Given a timestep, this adjusts it slightly so that there are an integer # of timesteps per each period
        this is useful when calculating the triangle wave periodically
        '''
        if self.triangle_set == False:
            raise Exception("")
        samples_per_period = int(np.ceil(self.period/dt))
        return self.period/samples_per_period

class FlatSquareSurface:
    def __init__(self, center, normal, velocity, size, albedo, pol_transform_vector = (0, 0)):
        '''
        Generates a square surface for the LiDAR to reflect off of
        center: center coordinates of the surface in the world frame (3 coordinates)
        normal: surface normal in the world frame (3-coordinate vector)
        velocity: velocity of the surface @ initialization (3-coordinate vector)
        size: width/height of the square
        albedo: the albedo of the material with the specular component excluded (SCE albedo)
        pol_transform_vector is a 1x2 vector and is a property of the material, which determines how the polarization is changed during the reflection
            - we can represent this as a 2-element vector where the first element gives the change in polarization and second element gives the change in phase
                this vector interacts with the Jones vector of the incident light wave to produce the according shift in polarizaion and phase
                the phase is the imaginary part of the polarization, x-y polarization is the real part
                - first element (delta) - cross-polarized fraction
                - second element (psi) - cross relative phase
        '''
        self.size = size
        self.center = np.asarray(center, float)
        self.velocity = np.asarray(velocity, float)
        self.albedo = albedo
        if not 0 <= pol_transform_vector[0] <= 1:
            raise Exception("Cross-polarization must be between 0 and 1")
        self.pol_transform_vector = pol_transform_vector
        self.generate_square_surface(normal)

    def generate_square_surface(self, normal):
        unit_normal = normal/(np.linalg.norm(np.asarray(normal, float))) #get the unit normal
        #get helper vector to define a vector in the plane
        #to define the flat surface, we need a vector on the plane
        #The cross product between any two vectors is perpindicular to both
        #   so we can take the cross product of any vector with the unit normal and it will be perpindicular to the unit normal and therefore lie in the plane
        helper = np.array([0.0, 0.0, 1.0]) if abs(unit_normal[2]) < 0.9 else np.array([1.0, 0.0, 0.0]) 
        u = np.cross(helper, unit_normal) #define first axis in the plane
        u = u/np.linalg.norm(u) #normalize
        v = np.cross(unit_normal, u) #second axis in the plane
        self.normal, self.u, self.v = unit_normal, u, v

    def get_surface_points(self):
        #gets points on the surface for plotting
        corners = np.array([
            self.center + (self.size/2)*self.u + (self.size/2)*self.v,
            self.center - (self.size/2)*self.u + (self.size/2)*self.v,
            self.center - (self.size/2)*self.u - (self.size/2)*self.v,
            self.center + (self.size/2)*self.u - (self.size/2)*self.v
        ])
        return corners

    def plot(self, ax, c:str = None):
        corners = self.get_surface_points()
        color = "lime" if c is None else c
        patch = Poly3DCollection([corners], alpha=0.3, facecolor=color, edgecolor="k", label = "surface")
        ax.add_collection3d(patch)

class Scanner:
    '''
    Base class: one rotation stage. Subclasses define get_angle (and set angular_speed);
    everything else works from that.
    '''
    def __init__(self, location, orientation, sweep_axis, scan_rate:float):
        self.location = np.asarray(location, float)
        self.orientation = np.asarray(orientation, float) #beam direction at angle 0
        self.sweep_axis = np.asarray(sweep_axis, float)
        self.scan_rate = scan_rate
        self.scan_period = 1/scan_rate
        self.scan_set = False
        self.angular_speed = None #max beam angular speed (rad/s); each subclass sets this
        if abs(np.dot(self.orientation, self.sweep_axis)) > 1e-9:
            raise Exception("Sweep axis must be perpendicular to the scanner orientation")

    def set_scan(self, start_time):
        self.start_time = start_time
        self.scan_set = True

    def end_scan(self, end_time):
        if self.scan_set == False:
            raise Exception("Stop called but scanner is not scanning")
        if end_time < self.start_time:
            raise Exception("End time of scan must be later than the start time")
        self.end_time = end_time
        self.scan_set = False

    #--- defined by each subclass ---
    def get_angle(self, time):
        raise NotImplementedError

    def get_edges(self, t0, t1):
        '''Times in [t0, t1] where the angle jumps (polygon facets). None by default'''
        return np.array([])

    #--- shared by all subclasses ---
    def rotate(self, vectors, time):
        '''
        Rotate vectors (3,) or (N,3) about sweep_axis by get_angle(time) (Rodrigues' rotation formula, as in your old get_direction)
        '''
        if self.scan_set == False:
            raise Exception("No angle to be had; sweep has not been set")
        theta = np.asarray(self.get_angle(time), float)[..., None]
        v, k = np.asarray(vectors, float), self.sweep_axis
        return v*np.cos(theta) + np.cross(k, v)*np.sin(theta) + k*(v @ k)[..., None]*(1 - np.cos(theta))

    def get_direction(self, time):
        return self.rotate(self.orientation, time)

    def get_position(self, time):
        return np.broadcast_to(self.location, np.shape(time) + (3,))

    def get_velocity(self, time):
        return np.zeros(np.shape(time) + (3,))

    def get_spot_time(self, distance, beam_waist, wavelength):
        rayleigh_range = np.pi*beam_waist**2/wavelength
        waist_at_surface = beam_waist*np.sqrt(1 + (distance/rayleigh_range)**2)
        theta_step = 2*np.arctan2(waist_at_surface, 2*distance)
        return theta_step/self.angular_speed

    def get_segment_time(self, beam_waist, wavelength, max_range = 200, safety = 0.8):
        return safety*self.get_spot_time(max_range, beam_waist, wavelength)

    def get_angular_rate(self, time):
        return np.full(np.shape(time), self.angular_speed) #constant rate (polygon); gimbal overrides

class PolygonScanner(Scanner):
    def __init__(self, location, orientation, sweep_axis, scan_rate, FOV):
        """
        Location: the location of the scanner
        orientation: the orientation of the scanner
        """
        super().__init__(location, orientation, sweep_axis, scan_rate)
        self.FOV = FOV
        self.angular_speed = np.radians(self.FOV)*self.scan_rate #useful for when we pass this through to the probe

    def get_angle(self, time):
        '''
        If the sweep has been initiated, this function gives the angle of the scanner at this point in time
        '''
        if self.scan_set == False:
            raise Exception("No angle to be had; sweep has not been set")
        time = np.asarray(time, float)
        fraction = ((time - self.start_time)/self.scan_period) % 1 #get how far along in the scan we are; reset at the end of each scan
        theta = np.radians(self.FOV)*(fraction - 0.5) #given how far along in the sweep we are, get the angle
        return theta

    def get_edges(self, t0, t1):
        '''Times in [t0, t1] where the beam jumps from one facet to the next'''
        k0 = np.ceil((t0 - self.start_time)/self.scan_period)
        k1 = np.floor((t1 - self.start_time)/self.scan_period)
        return self.start_time + self.scan_period*np.arange(k0, k1 + 1)

class GimbalScanner(Scanner):
    def __init__(self, location, orientation, sweep_axis, scan_rate, FOV, profile = "sine", phase = 0.0,
                 lever_arm = (0, 0, 0), backlash = 0.0, endpoint_std = 0.0, noise_duration = 1.0, seed = None):
        '''
        location: pivot point of the gimbal
        orientation: beam direction at the centre of the swing
        sweep_axis: gimbal rotation axis
        scan_rate: full back-and-forth swings per second
        FOV: nominal peak-to-peak swing angle (degrees)
        profile: "sine" (resonant/servo swing) or "triangle" (constant speed, instant reversal)
        phase: starting phase of the swing (radians)
        lever_arm: vector from pivot to optics at the centre of the swing (m)
        backlash: gear play (degrees); output lags b/2 and holds for b at each reversal
        endpoint_std: random error in each swing extreme (degrees)
        noise_duration: length of the noise realization drawn at set_scan (s)
        seed: random seed (None = different every run)
        '''
        super().__init__(location, orientation, sweep_axis, scan_rate)
        self.FOV = FOV
        self.profile = profile
        self.phase = phase
        self.lever_arm = np.asarray(lever_arm, float)
        self.backlash = np.radians(backlash)
        self.endpoint_std = np.radians(endpoint_std)
        self.noise_duration = noise_duration
        self.rng = np.random.default_rng(seed)
        amp = np.radians(FOV)/2
        if profile == "sine":
            self.angular_speed = amp*2*np.pi*scan_rate #peak rate, at the centre of the swing
        elif profile == "triangle":
            self.angular_speed = 2*np.radians(FOV)*scan_rate
        else:
            raise Exception("profile must be 'sine' or 'triangle'")
        if amp > 0:
            self.angular_speed *= 1 + 3*self.endpoint_std/amp #allow for swings up to 3 sigma larger

    def set_scan(self, start_time):
        super().set_scan(start_time)
        #one random amplitude per swing extreme, drawn once so every get_angle call agrees
        self.k0 = int(np.floor(self.phase/np.pi))
        n_ext = int(np.ceil(2*self.noise_duration*self.scan_rate)) + 2
        self.amps = np.radians(self.FOV)/2 + self.endpoint_std*self.rng.standard_normal(n_ext)

    def _cycle(self, time):
        return 2*np.pi*(np.asarray(time, float) - self.start_time)*self.scan_rate + self.phase

    def _shape(self, x):
        '''Unit swing shape and its derivative with respect to x'''
        if self.profile == "sine":
            return np.sin(x), np.cos(x)
        return (2/np.pi)*np.arcsin(np.sin(x)), (2/np.pi)*np.sign(np.cos(x))

    def _parts(self, time):
        x = self._cycle(time)
        k = np.floor(x/np.pi).astype(int) #each [k*pi, (k+1)*pi] holds exactly one extreme
        s = 1 - 2*(k % 2) #+1 peak, -1 trough
        before = (x - k*np.pi) < np.pi/2 #moving toward the extreme?
        a = self.amps[np.clip(k - self.k0, 0, len(self.amps) - 1)]
        g, dg = self._shape(x)
        return s, before, a, g, dg

    def get_angle(self, time):
        s, before, a, g, dg = self._parts(time)
        half_b = self.backlash/2
        #backlash: lag b/2 while driving, hold at a - b/2 after reversal until re-engaged
        return s*np.minimum(s*a*g + np.where(before, -half_b, half_b), a - half_b)

    def get_angular_rate(self, time):
        s, before, a, g, dg = self._parts(time)
        half_b = self.backlash/2
        engaged = before | (s*a*g + half_b < a - half_b)
        return np.where(engaged, a*2*np.pi*self.scan_rate*dg, 0.0)

    def get_position(self, time):
        return self.location + self.rotate(self.lever_arm, time)

    def get_velocity(self, time):
        omega = self.get_angular_rate(time)[..., None]*self.sweep_axis #angular velocity vector
        return np.cross(omega, self.rotate(self.lever_arm, time)) #v = omega x r

class CompositeScanner(Scanner):
    '''
    inner: scanner mounted on the outer stage (e.g. PolygonScanner)
    outer: stage that carries it (e.g. GimbalScanner)
    The inner scanner's location, orientation and sweep_axis are given in world coordinates
    with the outer stage at angle 0.
    '''
    def __init__(self, inner, outer):
        self.inner = inner
        self.outer = outer
        self.location = outer.location #pivot of the outer stage
        self.orientation = inner.orientation #beam direction with both stages at angle 0
        self.scan_set = False
        self.angular_speed = inner.angular_speed + outer.angular_speed #worst case: rates add

    def set_scan(self, start_time):
        self.inner.set_scan(start_time)
        self.outer.set_scan(start_time)
        self.start_time = start_time
        self.scan_set = True

    def get_angle(self, time):
        raise Exception("A composite scanner has no single angle; use get_direction")

    def get_direction(self, time):
        return self.outer.rotate(self.inner.get_direction(time), time)

    def get_position(self, time):
        r = self.inner.get_position(time) - self.outer.location #optics relative to the outer pivot
        return self.outer.location + self.outer.rotate(r, time)

    def get_velocity(self, time):
        r = self.get_position(time) - self.outer.location
        omega = self.outer.get_angular_rate(time)[..., None]*self.outer.sweep_axis
        return self.outer.rotate(self.inner.get_velocity(time), time) + np.cross(omega, r) #v = R v_inner + omega x r

    def get_edges(self, t0, t1):
        return np.union1d(self.inner.get_edges(t0, t1), self.outer.get_edges(t0, t1))

class Scene:
    '''
    - This scene class is to demonstrate the python code
    - The scene is passed only into the probe
    - In ISAAC Sim, we will define a class with the same functions that we can
    plug into the probe module
    '''
    def __init__(self, surfaces:list):
        '''
        surfaces should be a list of FlatSquareSurfaces that make up the scene
        '''
        self.surfaces = surfaces
        self.get_info_from_surfaces()

    def get_info_from_surfaces(self):
        '''
        Get surface info that will make the other calculations more effecient
        '''
        self.centers = np.array([s.center for s in self.surfaces]) #(M, 3)
        self.normals = np.array([s.normal for s in self.surfaces])
        self.us = np.array([s.u for s in self.surfaces])
        self.vs = np.array([s.v for s in self.surfaces])
        self.half_sizes = np.array([s.size/2 for s in self.surfaces])
        self.albedos = np.array([s.albedo for s in self.surfaces], float)
        self.pol_transforms = np.array([s.pol_transform_vector for s in self.surfaces], float) #(M, 2): delta, psi
        self.velocities = np.array([s.velocity for s in self.surfaces], float) #(M, 3)

    def get_hit_point(self, origin, direction):
        '''
        Given the scene and an orientation of the probe, generate give the surface which was hit,
        the location of the intersection, and the distance
        '''
        origin = np.asarray(origin, float)
        direction = np.asarray(direction, float)
        direction = direction/np.linalg.norm(direction, axis = -1, keepdims = True)
        single = direction.ndim == 1 #determine whether we have a single array or multiple
        origins = np.broadcast_to(origin, direction.shape).reshape(-1, 3) #(N, 3)
        directions = direction.reshape(-1, 3)
        
        #1. distance along each ray to each surface's plane: s = ((c - o).n)/(d.n)
        denom = directions @ self.normals.T #(N, M)
        numer = np.einsum("mk,mk->m", self.centers, self.normals)[None, :] - origins @ self.normals.T
        with np.errstate(divide = "ignore", invalid = "ignore"):
            s = numer/denom

        #2. where each ray meets each plane, in each surface's own (u, v) coordinates
        points = origins[:, None, :] + s[..., None]*directions[:, None, :] #(N, M, 3)
        rel = points - self.centers[None, :, :]
        x = np.einsum("nmk,mk->nm", rel, self.us)
        y = np.einsum("nmk,mk->nm", rel, self.vs)

        #3. keep hits that are in front of the ray & inside the square
        valid = (np.abs(denom) > 1e-12) & (s > 0) & (np.abs(x) <= self.half_sizes) & (np.abs(y) <= self.half_sizes)
        s = np.where(valid, s, np.inf)

        #4. nearest surface for each ray
        nearest = np.argmin(s, axis = 1)
        rows = np.arange(len(nearest))
        distance = s[rows, nearest]
        hit_mask = np.isfinite(distance)
        safe_distance = np.where(hit_mask, distance, 0.0)
        hit_point = np.where(hit_mask[:, None], origins + safe_distance[:, None]*directions, np.nan)
        hit_index = np.where(hit_mask, nearest, -1)

        if single:
            if not hit_mask[0]:
                return None, np.inf, None
            return hit_point[0], distance[0], int(hit_index[0])
        return hit_point, distance, hit_index

    def get_surface_properties(self, hit):
        '''
        Optical properties of the surface that was hit
        hit: a surface (single ray) or an array of surface indices (batch of r
        ays; -1 = miss)
        Returns (albedo, pol_transform_vector); misses give nan
        '''
        hit = np.asarray(hit)
        miss = hit < 0
        idx = np.where(miss, 0, hit)
        albedo = np.where(miss, 0.0, self.albedos[idx])
        pol_transform = np.where(miss[..., None], 0.0, self.pol_transforms[idx])
        if hit.ndim == 0:
            return float(albedo), pol_transform
        return albedo, pol_transform

    def get_velocity(self, hit, hit_point):
        '''
        Given the hit point, return the velocity of the surface at this point 
        '''
        hit = np.asarray(hit)
        miss = hit < 0
        idx = np.where(miss, 0, hit)
        return np.where(miss[..., None], 0.0, self.velocities[idx])

    def get_normal(self, hit):
        '''Unit normal of the surface that was hit (misses give (0, 0, 0))'''
        hit = np.asarray(hit)
        miss = hit < 0
        idx = np.where(miss, 0, hit)
        normals = self.normals[idx]/np.linalg.norm(self.normals[idx], axis = -1, keepdims = True)
        return np.where(miss[..., None], 0.0, normals)

class BeamOptics:
    '''
    THis class handles the beam optics so that we can pas any sort of beam into the probe
    Gaussian beam leaving the probe, described by its waist radius & the waist's distance from the probe
        w(R) = w0*sqrt(1 + ((R - z0)/z_R)^2),  z_R = pi*w0^2*n/(M2*lamda)
        (Gaussian beam radius & Rayleigh range: Edmund Optics, Gaussian Beam Propagation, Eqs. 2-3; M2 enters as a slower-converging beam)
    Make one with BeamOptics.collimated(...), BeamOptics.focused(...) or BeamOptics.focused_at(...), or give w0 & z0 directly
    '''
    def __init__(self, waist_radius:float, waist_distance:float = 0.0, lamda:float = 1550e-9, n:float = 1.0, M2:float = 1.0):
        self.waist_radius = waist_radius #w0 (m)
        self.waist_distance = waist_distance #z0: distance from the probe to the waist (m); 0 = waist at the probe
        self.lamda, self.n, self.M2 = lamda, n, M2
        self.rayleigh_range = np.pi*waist_radius**2*n/(M2*lamda)

    @classmethod
    def collimated(cls, aperture_diameter, lamda = 1550e-9, n = 1.0, M2 = 1.0):
        '''Waist at the probe, filling the aperture (the current model)'''
        return cls(aperture_diameter/2, 0.0, lamda, n, M2)

    @classmethod
    def focused(cls, aperture_diameter, focal_length, lamda = 1550e-9, n = 1.0, M2 = 1.0):
        '''
        Collimated beam (waist at the lens, radius = aperture/2) focused by a lens of focal length f
            w0' = w0/sqrt(1 + (z_R/f)^2),   z0' = f/(1 + (f/z_R)^2)
            (Self's equations with the input waist at the lens, s = 0: Edmund Optics, Gaussian Beam Propagation, Eqs. 17 & 20)
        The waist lands closer than f (focal shift), and never farther than z_R/2
        '''
        w_in = aperture_diameter/2
        zR_in = np.pi*w_in**2*n/(M2*lamda)
        w0 = w_in/np.sqrt(1 + (zR_in/focal_length)**2)
        z0 = focal_length/(1 + (focal_length/zR_in)**2)
        return cls(w0, z0, lamda, n, M2)

    @classmethod
    def focused_at(cls, aperture_diameter, focus_distance, lamda = 1550e-9, n = 1.0, M2 = 1.0):
        '''
        Focused so the waist sits at focus_distance; solves z0' = f/(1 + (f/z_R)^2) for f (my rearrangement)
            (z0'/z_R^2) f^2 - f + z0' = 0  ->  f = z_R^2 (1 - sqrt(1 - 4 z0'^2/z_R^2))/(2 z0')   (shorter-focal-length root)
        Only possible for focus_distance <= z_R/2
        '''
        w_in = aperture_diameter/2
        zR_in = np.pi*w_in**2*n/(M2*lamda)
        if focus_distance > zR_in/2:
            raise Exception(f"Can't focus at {focus_distance} m: the farthest waist for this aperture is z_R/2 = {zR_in/2:.2f} m")
        f = zR_in**2*(1 - np.sqrt(1 - 4*focus_distance**2/zR_in**2))/(2*focus_distance)
        return cls.focused(aperture_diameter, f, lamda, n, M2)

    def beam_radius(self, distance):
        '''1/e^2 intensity radius at distance(s) from the probe (m)'''
        return self.waist_radius*np.sqrt(1 + ((np.asarray(distance, float) - self.waist_distance)/self.rayleigh_range)**2)

    def min_angular_size(self, r_min:float = 0.1, r_max:float = 200, n_points:int = 2000):
        '''
        Smallest angle the spot subtends from the probe over [r_min, r_max]: 2 atan(w(R)/(2R)) (as in Scanner.get_spot_time)
        A focused beam's smallest angle is near its waist, not at the farthest range
        '''
        R = np.geomspace(r_min, r_max, n_points)
        return float(np.min(2*np.arctan2(self.beam_radius(R), 2*R)))

class Probe:
    '''
    Currently only used to define aperture size to get reflected signal from diffuse reflection
    The "probe" is the optical package which transmits the light into free space
    '''
    def __init__(self, aperture_diameter, position, orientation, velocity, efficiency:float=0.3, optics:BeamOptics=None):
        '''
        To do the power adjustment for coherent detection given by Piggott, we need to 
        define the area of the beam
        As a first approximation, we let the beam and probe have the same diameter
        '''
        self.aperture_diameter = aperture_diameter
        self.position = np.asarray(position, float)
        self.orientation = np.asarray(orientation, float)
        self.velocity = np.asarray(velocity, float)
        self.beam_diameter = aperture_diameter
        self.optics = optics if optics is not None else BeamOptics.collimated(aperture_diameter) #pass in the BeamOptics, default to a collimated beam
        self.efficiency = efficiency
        self.get_characteristics()

    def get_characteristics(self):
        '''
        gets useful values derived from params
        '''
        self.aperture_area = np.pi*(self.aperture_diameter/2)**2

    def get_backscatter(self, scene, emitted_light:LightWave, medium:PropagationMedium, scanner = None):
            scene = scene if hasattr(scene, "get_hit_point") else Scene([scene]) #Still accept flat square surfaces
            if scanner is not None:
                return self.get_scanned_backscatter(scene, emitted_light, medium, scanner)
            #0. Set the diameter of the emitted light wave
            emitted_light.beam_diameter = self.beam_diameter
            #1. Determine location of intersection between the incident light and surface (return None if no intersection)
            #intersection = self.get_intersection(scene, emitted_light) !!Old, before I was passing in Scene
            intersection, distance, hitID = scene.get_hit_point(emitted_light.position, emitted_light.orientation)
            #OLD, before incorporating the Scene
            #if type(intersection) == type(None):
            #    raise Exception("Light does not intersect surface")
            if intersection is None: ##If we're not hitting any surface, return a light wave w/ no power
                no_return = LightWave(lamda = emitted_light.lamda, time = emitted_light.time,
                                      power = emitted_light.power*0, phase = emitted_light.phase*0,
                                      polarization = emitted_light.polarization, position = self.position,
                                      orientation = -emitted_light.orientation, beam_diameter = self.beam_diameter)
                return None, None, no_return, np.inf
            #distance = np.linalg.norm(intersection - emitted_light.position) OLD, before incorporating Scene
            #2. Propagate light wave forward to the intersection point
            light_at_surface = emitted_light.propagate(medium = medium, point = intersection)
            #3. Determine the reflected waves
            
            #get properties from the surface that we are hitting
            albedo, pol_transform_vector = scene.get_surface_properties(hitID)
            surface_velocity = scene.get_velocity(hitID, intersection)
            
            reflection_at_surface = self.get_diffuse_reflection(light_at_surface, albedo, surface_velocity, pol_transform_vector, distance, intersection, medium)
            #4. Propagate reflected wave back to the probe
            reflection_at_probe = reflection_at_surface.propagate(medium = medium, point = self.position)
            return light_at_surface, reflection_at_surface, reflection_at_probe, distance

    def get_scan_geometry(self, scene, emitted_light, scanner):
        #1. Split the emission time into uniform segments
        t_start, t_end = float(emitted_light.time[0]), float(emitted_light.time[-1])
        dt_seg = 0.25*self.optics.min_angular_size()/scanner.angular_speed #shortest time for the beam to cross its own spot        
        n_seg = int(np.ceil((t_end - t_start)/dt_seg))
        seg_start = t_start + dt_seg*np.arange(n_seg)
        seg_mid = seg_start + dt_seg/2
    
        #2. Beam direction at the middle of each segment
        directions = scanner.get_direction(seg_mid)
    
        #3. One batch ray cast for all segments
        hit_points, distances, hitIDs = scene.get_hit_point(scanner.location, directions)
    
        #4. Surface properties for every segment (misses give 0)
        albedos, pol_transforms = scene.get_surface_properties(hitIDs)
        velocities = scene.get_velocity(hitIDs, hit_points)
        hit = hitIDs >= 0
        return seg_start, seg_mid, directions, hit_points, distances, hitIDs, albedos, pol_transforms, velocities, hit

    def get_scanned_physics(self, scene, emitted_light, medium, scanner, geometry=None):
        if geometry is None:
            geometry = self.get_scan_geometry(scene, emitted_light, scanner)
        seg_start, seg_mid, directions, hit_points, distances, hitIDs, albedos, pol_transforms, velocities, hit = geometry
        #5. Per-segment physics (same formulas as get_diffuse_reflection, one value per segment)
        n = medium.refractive_index.n
        safe_dist = np.where(hit, distances, 1.0) #avoid inf for misses (their power is zeroed below)
        beam_dirs = directions/np.linalg.norm(directions, axis = 1, keepdims = True)

        #get scaling for Lambert's law
        normals = scene.get_normal(hitIDs)
        cos_inc = np.abs(np.einsum("ij,ij->i", beam_dirs, normals)) #cosine of the incidence angle (Lambert)
        cos_inc = np.where(hit, np.maximum(cos_inc, 1e-3), 1.0) #misses: 1 (power is 0 anyway); cap grazing

        #round-trip delay
        delays = 2*n*safe_dist/C

        #Piggott power factor
        beam_radius = self.optics.beam_radius(safe_dist)
        A_eff = np.pi*beam_radius**2/cos_inc #beam footprint on the tilted surface (Piggott's A_eff is a surface-plane area)
        power_factors = np.where(hit, (emitted_light.lamda**2)*self.efficiency*albedos/(2*np.pi*A_eff), 0.0)

        #Doppler factor
        v_rel = np.einsum("ij,ij->i", velocities - self.velocity, beam_dirs)
        dopplers = (1 - v_rel/C)/(1 + v_rel/C)

        #speckle-free: one constant carrier phase for the whole scan, set by the first surface hit
        R_ref = distances[hit][0] if hit.any() else 0.0
        carrier_phase = -4*np.pi*n*R_ref/emitted_light.lamda

        #polarization: one reflected Jones vector per segment (misses have (0, 0), i.e. unchanged; their power is 0 anyway)
        polarization = self.get_reflected_polarization(emitted_light.polarization, pol_transforms) #(n_seg, 2)

        return seg_start, delays, power_factors, dopplers, carrier_phase, polarization, hit   #temporary, for checking

    def get_scanned_backscatter(self, scene, emitted_light, medium, scanner):
        """
        The function to get the returned signal once we're at the surface
        Since there will be interference when the beam moves to a close surface, we will need to interfre the signals
        We avoid this for now by returning various light segments which are certainly not interfering
        """
        geometry = self.get_scan_geometry(scene, emitted_light, scanner)
        seg_start, seg_mid, directions, hit_points, distances, hitIDs, albedos, pol_transforms, velocities, hit = geometry
        seg_start, delays, power_factors, dopplers, carrier_phase, polarization, hit = self.get_scanned_physics(scene, emitted_light, medium, scanner, geometry = geometry)

        #6a. Number of layers
        dt_seg = seg_start[1] - seg_start[0] if len(seg_start) > 1 else np.inf
        n_layers = 2
        while n_layers < len(delays):
            both = hit[:-n_layers] & hit[n_layers:]
            overlap = (delays[:-n_layers] - delays[n_layers:]) >= (n_layers - 1)*dt_seg - 1e-12 #small margin for the boundary hand-off
            if not np.any(both & overlap):
                break
            n_layers += 1

        #6b. Which segment each emitted sample belongs to; drop samples from misses
        t_all = emitted_light.time
        dt_sample = float(t_all[1] - t_all[0])
        delta = 1e-6*dt_sample #width of the hand-off between neighbouring segments
        seg_start_x = xp.asarray(seg_start)
        seg_end_x = xp.minimum(seg_start_x + dt_seg, t_all[-1])
        seg = xp.clip(((t_all - seg_start[0])/dt_seg).astype(int), 0, len(seg_start) - 1)
        keep = xp.asarray(hit)[seg] & ((t_all - seg_start_x[seg]) > delta) & ((seg_end_x[seg] - t_all) > delta) #boundary samples replace any sample sitting on a segment edge
        if not bool(keep.any()):
            no_return = LightWave(lamda = emitted_light.lamda, time = emitted_light.time, power = emitted_light.power*0,
                                  phase = emitted_light.phase*0, polarization = emitted_light.polarization, position = self.position,
                                  orientation = -scanner.orientation, beam_diameter = self.beam_diameter)
            return hit_points, None, [no_return], distances

        #6c. Returned light: Doppler/power/delay applied to any emission times
        t0, phi0 = emitted_light.time[0], emitted_light.phase[0]
        fc = C/emitted_light.lamda
        delays_x, power_x, doppler_x = xp.asarray(delays), xp.asarray(power_factors), xp.asarray(dopplers)
                #speckle-free: no phase jump when the delay changes between segments (only the envelope delay moves)
        f_dev = (xp.interp(seg_start_x + dt_sample, t_all, emitted_light.phase) - xp.interp(seg_start_x - dt_sample, t_all, emitted_light.phase))/(2*dt_sample) #2*pi*(f - fc) at each segment start
        steps = xp.concatenate([xp.zeros(1), f_dev[1:]*(delays_x[1:] - delays_x[:-1])])
        offset_x = xp.cumsum(steps)
        doppler_phase_x = xp.concatenate([xp.zeros(1), xp.cumsum(2*np.pi*fc*(doppler_x[:-1] - 1)*dt_seg)]) #Doppler phase accumulated up to each segment start (integral of the Doppler shift)
        def returned(t_emit, P_emit, phi_emit, s):
            k = doppler_x[s]
            return (t_emit + delays_x[s], P_emit*power_x[s],
                        doppler_phase_x[s] + 2*np.pi*fc*(k - 1)*(t_emit - seg_start_x[s]) + k*phi_emit + (1 - k)*phi0 + carrier_phase + offset_x[s])
        seg = seg[keep]
        rx_time, rx_power, rx_phase = returned(t_all[keep], emitted_light.power[keep], emitted_light.phase[keep], seg)

        #6d. Build each layer: real samples, plus at every segment boundary a hand-off of width delta
        #    start: (start, 0) -> (start + delta, P);  end: (end, P) -> (end + delta, 0)
        #    neighbouring segments cross-fade over the same delta, so the layers sum to the true continuous return
        n_seg = len(seg_start)
        counts = xp.bincount(seg, minlength = n_seg) #real samples per segment
        seg_ids = xp.arange(n_seg)
        hit_x = xp.asarray(hit)
        layers = []
        polarization_x = xp.asarray(polarization) #(n_seg, 2) on the device, for indexing by segment
        t_lo = float((seg_start + delays)[hit].min()) - delta; t_hi = float((seg_end_x + delays_x)[hit_x].max()) + 2*delta #common span: just outside the first & last returned light
        for L in range(n_layers):
            segs_L = xp.flatnonzero(hit_x & (seg_ids % n_layers == L)) #every hit segment in this layer, even ones with no samples
            if segs_L.size == 0:
                continue
            m = (seg % n_layers) == L
            tl, pl, ql, sl = rx_time[m], rx_power[m], rx_phase[m], seg[m]
            #exact emitted values at each segment's start & end
            ts2 = seg_start_x[segs_L] + delta
            te = seg_end_x[segs_L]
            rs, Ps, qs = returned(ts2, xp.interp(ts2, t_all, emitted_light.power), xp.interp(ts2, t_all, emitted_light.phase), segs_L)
            re, Pe, qe = returned(te, xp.interp(te, t_all, emitted_light.power), xp.interp(te, t_all, emitted_light.phase), segs_L)
            #each segment's block: [start 0, start P, real samples..., end P, end 0]; place everything directly (no sort)
            cnt = counts[segs_L]
            block = cnt + 4
            off = xp.cumsum(block) - block #where each segment's block starts
            size = int(block.sum())
            pos = xp.full(n_seg, -1); pos[segs_L] = xp.arange(segs_L.size) #segment id -> position in this layer
            p = pos[sl]
            rank = xp.arange(sl.size) - (xp.cumsum(cnt) - cnt)[p] #index of each real sample within its segment
            idx_real = off[p] + 2 + rank
            time, power, phase = xp.empty(size), xp.zeros(size), xp.empty(size)
            time[idx_real], power[idx_real], phase[idx_real] = tl, pl, ql
            time[off], phase[off] = rs - delta, qs
            time[off + 1], power[off + 1], phase[off + 1] = rs, Ps, qs
            time[off + 2 + cnt], power[off + 2 + cnt], phase[off + 2 + cnt] = re, Pe, qe
            time[off + 3 + cnt], phase[off + 3 + cnt] = re + delta, qe
            #pad every layer to the same start & end so each interference call returns the same time grid
            time = xp.concatenate([xp.array([t_lo]), time, xp.array([t_hi])])
            power = xp.concatenate([xp.zeros(1), power, xp.zeros(1)])
            phase = xp.concatenate([phase[:1], phase, phase[-1:]])
            layers.append(LightWave(lamda = emitted_light.lamda, time = time, power = power, phase = phase,
                                    position = self.position, orientation = -scanner.orientation, beam_diameter = self.beam_diameter,
                                    polarization = polarization_x[segs_L], polarization_times = rs - delta))
        return hit_points, None, layers, distances

    def get_diffuse_reflection(self, incident_wave, albedo, surface_velocity, pol_transform_vector, distance, intersection_point, medium:PropagationMedium):
        '''
        Given an incident light wave, this method returns the reflected wave
        *A real diffuse reflection from a single point gets some constant noise in the phase
            diff surface locations give different noise, so if we assume we're reflecting off the single location, we can assume constant phase noise
            We leave this phenomenon out for now, but it may become important once we are scanning an entire surface
        *also ignoring polarization for now
        '''
        #===================================
        #OLD
        #Before Adding Piggott
        #Piggott's derivation from the 2025 paper negates the need for this
        #we keep it in for now for reference
        #incidence_angle_cosine = np.abs(-np.dot(incident_wave.orientation, surface.normal)) #take dot product of the 2 vectors to get cosine between them (flip wave vector so it's same orientation as surface normal)
        #power_adjustment_per_steradian = (surface.albedo/np.pi)*incidence_angle_cosine #get power per steradian using Lambert's cosing law
        #solid_angle = self.aperture_area/distance**2 #get # of steradians occupied by the probe (solid angle)
        #power_adjustment_diffuse = power_adjustment_per_steradian*solid_angle
        #===================================

        #2. Get power adjustment for coherent LiDAR
        #   from Piggott:
        #       <P> = lambda^2*eta*rho*P/(2*pi*A_eff)
        #           lambda is the wavelength of the light
        #           P is the power of the reflected beam
        #           A is the effective area of the beam @ the surface
        #           eta is the optical effeciency of the probe
        #           rho is the albedo of the material
        #   Piggot's equation does not give distance explicitly, but we need distance to find the area of the beam on the surface
        beam_radius_at_surface = self.optics.beam_radius(distance)
        A_eff = np.pi*beam_radius_at_surface**2
        power_adjustment = ((incident_wave.lamda**2)*self.efficiency*albedo)/(2*np.pi*A_eff)

        #3. Modify the power
        final_returned_power = incident_wave.power*power_adjustment

        #2. get the orientation of the reflected wave
        new_orientation = (self.position - intersection_point)/distance

        #3. Adjust the phase according to the doppler shift
        relative_vector_velocity = surface_velocity - self.velocity #get relative velocity between probe & surface
        beam_direction = (intersection_point - self.position)/distance #beam direction unit vector
        v_rel = np.dot(relative_vector_velocity, beam_direction) #take dot product to get relative velocity along the beam axis
        carrier_freq = C/incident_wave.lamda #get the carrier frequency of the incident light
        k = (1 - v_rel/C)/(1 + v_rel/C)
        t, phi = incident_wave.time, incident_wave.phase
        doppler_shifted_phase = 2*np.pi*carrier_freq*(k - 1)*(t - t[0]) + k*phi + (1 - k)*phi[0]

        #4. Adjust the polarization from the surface properties
        new_polarization = self.get_reflected_polarization(incident_wave.polarization, pol_transform_vector)

        #3. Return the light wave
        return LightWave(lamda = incident_wave.lamda, 
                         time = incident_wave.time, 
                         power = final_returned_power, 
                         phase = doppler_shifted_phase, 
                         polarization = new_polarization, 
                         position = intersection_point, 
                         orientation = new_orientation,
                         beam_diameter = incident_wave.beam_diameter)

    def get_intersection(self, surface:FlatSquareSurface, emitted_light:LightWave):
        #1. define a rotation matrix to convert ray coordinates from world frame to surface (plane) frame
        rotation = np.vstack([surface.u, surface.v, surface.normal]) 
        #2. Transform ray into surface frame
        position_in_plane = rotation @ (emitted_light.position - surface.center)
        orientation_in_plane = rotation @ emitted_light.orientation
        #handle cases where there will certainly not be an intersection
        if abs(orientation_in_plane[2]) < 1e-12: #light is, for all intents & purposes, parallel to the surface
            return None
        t = -position_in_plane[2]/orientation_in_plane[2]
        #3. Solve for the intersection point
        intersection_x, intersection_y = position_in_plane[:2] + t*orientation_in_plane[:2] #get intersection in plane coordinates
        intersection = surface.center + intersection_x*surface.u + intersection_y*surface.v
        return intersection

    def get_reflected_polarization(self, incident_polarization, pol_transform_vector):
        '''
        Function to get the polarization change from the incident wave on the surface
        We are ignoring speckle for now and modeling the surface as having an unchanging polarization transform vector
        pol_transform_vector: 2x1 vector which is a property of the surface that defines the polarization change when the light is reflected
        '''
        pol = np.asarray(pol_transform_vector, dtype = float)
        cross_polarization, cross_phase = pol[..., 0, None], pol[..., 1, None] #(1,) for one surface, (n, 1) for n segments
        J_incident = np.asarray(incident_polarization, dtype = complex) #get the incident jones vector
        J_incident = J_incident/np.linalg.norm(J_incident) #normalize the incident Jones vector
        J_perpindicular = orthogonal_jones(J_incident) #get the perpindicular Jones vector
        J_reflected = np.sqrt(1 - cross_polarization)*J_incident + np.sqrt(cross_polarization)*np.exp(1j*cross_phase)*J_perpindicular
        return J_reflected

class PolarizingBeamSplitter:
    '''
    Class for the polarization-dependent beam splitter
    '''
    def __init__(self, axis_1_jones:tuple = (1, 0), loss:float=0):
        '''
        axis_1_jones is the jones vector for the first axis
        loss is the optical loss of the system
        '''
        #define the polarization jones vectors for the output waves as axis1 and axis2
        axis_1 = np.asarray(axis_1_jones, dtype = complex)
        self.axis_1 = axis_1/np.linalg.norm(axis_1) #normalized jones vector of output 1
        self.axis_2 = orthogonal_jones(self.axis_1)
        if not 0 <= loss <=1:
            raise Exception(f"Beam splitter loss must be between 0 and 1")
        self.loss = loss

    def project(self, incoming_polarization):
        """
        Given the polarization of the incoming light, this gets the power fraction and phase emitted on each path
        """
        J = np.asarray(incoming_polarization, dtype = complex)
        J = J/np.linalg.norm(J)
        return complex(np.vdot(self.axis_1, J)), complex(np.vdot(self.axis_2, J))

    def split(self, incident_light):
        '''
        Split the input light in the two polarization directions
        Works for one polarization or time-varying pieces: each sample uses the piece in effect at its time
        '''
        outputs = []
        J = xp.atleast_2d(xp.asarray(incident_light.polarization, dtype = complex)) #(M, 2); M = 1 for a single vector
        J = J/xp.linalg.norm(J, axis = 1, keepdims = True)
        idx = incident_light.polarization_index(incident_light.time) #piece of each sample (all 0 for a single vector)
        for axis in (self.axis_1, self.axis_2):
            amplitude = J @ xp.asarray(axis).conj() #axis^dagger J for every piece, (M,)
            frac_piece = xp.abs(amplitude)**2*(1 - self.loss) #power fraction per piece
            shift_piece = xp.angle(amplitude) #phase shift per piece
            outputs.append(LightWave(lamda = incident_light.lamda, time = incident_light.time,
                                     power = incident_light.power*frac_piece[idx], phase = incident_light.phase + shift_piece[idx],
                                     polarization = axis, position = incident_light.position,
                                     orientation = incident_light.orientation, beam_diameter = incident_light.beam_diameter))
        return outputs[0], outputs[1] #each output is polarized along its PBS axis

class InternalOpticalPath:
    '''
    Class for holding optical paths (primarily transmitting and receiving) for the system
    '''
    def __init__(self, ref_delay, probe_delay, split_pct, split_loss, delay_to_PD, polarization_channels:bool=False, output_pol_axis:tuple = (1, 0), pbs_loss:float = 0):
        '''
        split_pct is how much of the splitter's power goes to the probe (ie 0.95 sends 95% to probe and 5% to reference)
        split_loss is how much power is lost internally
        ref and probe delays is the optical time delay for each leg
        delay_to_PD is the delay between the interference stage and the photodetector
        polarization_channels:
            If TRUE: this runs the two-channel system where the returned signal is passed through the polarizing beam splitter and each polarization is analyzed independently
            If FALSE: This runs the single-channel system that is polarization-agnostic
        output_pol_axis: the polarization of the laser output
            this will be the same as the 1st axis of the polarizing beam splitter if polarization_channels == True
            if polarization_channels == False, this doesn't do anything
        pbs_loss: if a 2-channel system, this gives the loss for the beam splitter
        '''
        self.ref_delay = ref_delay
        self.probe_delay = probe_delay
        self.pct = split_pct
        self.loss = split_loss
        self.delay_to_PD = delay_to_PD
        self.polarization_channels = polarization_channels
        if polarization_channels == True:
            self.pbs = PolarizingBeamSplitter(axis_1_jones = output_pol_axis, loss = pbs_loss) #build the polarizing beam splitt

    def propagate(self, light_wave:LightWave):
        '''
        This function propagates the probe and ref light to the end of their respective paths
        We model the splitting into probe and ref legs, but there is no time delay
            Add the time delay later when useful
        '''
        probe, ref = light_wave.split(pct = self.pct, loss = self.loss) #split the laser output into reference and probe paths
        #delay each path
        ref = ref.delay(self.ref_delay)
        ref = ref.rotate_polarization(45) if self.polarization_channels == True else ref #rotate the reference polarization 45 degrees if we're using the 2-channel system
        probe = probe.delay(self.probe_delay)
        self.ref = ref
        #return only the probe. The ref only needs to be stored internally, since it's only used for interfering
        return probe

    def interfere(self, collected_light):
        """
        The collected light can either be a single light wave (no scan), or the list of layers from scanning
        """
        if self.polarization_channels == False:
            interfered_signal = interfere_light(self.ref, collected_light, power_only = True) #use this if you care about the phase
            interfered_signal = interfered_signal.delay(self.delay_to_PD) #account for the optical path between interference and photodetector
            return interfered_signal
        else: #If we're using the 2-channel polarization system
            refs = self.pbs.split(self.ref) #split the reference path w/ the pbs so we get the polarized outputs (instead of at 45 degrees, where we'll lose half the power to interference)
            layers = collected_light if isinstance(collected_light, list) else [collected_light] #static path passes one wave
            splits = [self.pbs.split(layer) for layer in layers] #split every layer w/ the pbs: each entry is [channel 1, channel 2]
            split_light_waves = [[split[i] for split in splits] for i in range(2)] #regroup by channel: [channel 1 layers, channel 2 layers]
            interfered_signals = []
            for ref, light in zip(refs, split_light_waves):
                interfered_signal = interfere_light(ref, light, power_only = True)
                interfered_signal = interfered_signal.delay(self.delay_to_PD)
                interfered_signals.append(interfered_signal)
            return interfered_signals #first element is along the laser axis, second element is along the perpindicular axis
        
class Photodetector:
    '''
    Holds properties and performs function of the photodetector which is required to convert the signal from light to voltage
    '''
    def __init__(self, responsivity, bandwidth, NEP, transimpedance_gain, AC_filter:bool=True, noise:bool = True):
        '''
        responsivity is the conversion of watts to amps (given light power, what will be the current output) in A/W
        bandwidth is the bandwidth of the detector in dB
        NEP is noise equivalent power in W/(Hz^0.5)
        transimpedance gain gives the final voltage from the current
        If AC filter is on, this removes the DC component of the voltage. Standard for doppler velocimetry systems
        noise is a flag for whether to include or exclude noise
        '''
        self.responsivity = responsivity
        self.bandwidth = bandwidth
        self.NEP = NEP
        self.transimpedance_gain = transimpedance_gain
        self.AC_filter = AC_filter
        self.noise = noise

    def convert_signal(self, light_wave:LightWave):
        #1. Use responsivity to directly convert light wave to electric signal
        current = light_wave.power*self.responsivity

        #2. use NEP to add noise from the photodetection system
        noise_density_amps = self.responsivity*self.NEP #get the noise density in terms of Amps rather than Watts
        dt = float(light_wave.time[1] - light_wave.time[0]) #get the timestep of the light wave so we can get the Nyquist frequency
        nyquist = 1/(dt*2) #nyquist frequency; signal cannot give any frequencies above this & this is the level into which noise is distributed
        noise_distribution = noise_density_amps*np.sqrt(nyquist)
        #NEP noise in cupy
        NEP_noise = xp.random.normal(0, noise_distribution, size = current.size) #Calculate the NEP noise
    
        #NEP noise in numpy
        #NEP_noise = xp.asarray(np.random.normal(0, noise_distribution, size = current.size))

        #3. Add in shot noise
        sigma_i = xp.sqrt(2*Q*xp.abs(current)*nyquist)

        #shot noise in cupy
        shot_noise = xp.random.normal(0, 1, size = current.size)*sigma_i

        #shot noise in numpy
        #shot_noise = xp.asarray(np.random.normal(0, 1, size = current.size))*sigma_i

        #4. Add the noise sources into the signal
        if self.noise == True:
            current = current + NEP_noise + shot_noise

        #5. Do a low-pass filter at the detector bandwidth
        sampling_freq = 1/dt
        b, a = butter(1, self.bandwidth, btype = "low", fs = sampling_freq) #build the filter
        if xp == np:
            zi = lfilter_zi(b, a)*current[0] #set the starting state of the filter on our current signal
            current, final_state = lfilter(b, a, current, zi = zi) #apply the filter to the current
        elif xp == cp:
            b, a = cp.asarray(b), cp.asarray(a)
            zi = gpu_lfilter_zi(b, a)*current[0]
            current, final_state = gpu_lfilter(b, a, current, zi = zi)

        #6. use transimpedance gain to get voltage from current
        voltage = self.transimpedance_gain*current

        #7. AC filtering approximation: eliminae the DC component
        if self.AC_filter == True:
            voltage = voltage - voltage.mean()
        return voltage

class AnalogDigitalConverter:
    '''
    Models an analog-digital converter
    '''
    def __init__(self, sample_rate:float=1e10, resolution:float=12, full_scale_range:float=1.5):
        self.sample_rate = sample_rate
        self.resolution = resolution
        self.full_scale_range = full_scale_range
        self.LSB = full_scale_range/(2**resolution) #least significant bit

    def get_signal(self, input_times, input_voltages):
        #1. Sample the input at the ADC rate
        times = xp.arange(input_times[0], input_times[-1], 1/self.sample_rate) #resample the voltages @ the ADC rate
        voltages = xp.interp(times, input_times, input_voltages)

        #2. clip the voltages to input range & round to nearest quantization
        voltages = xp.clip(voltages, -self.full_scale_range/2, self.full_scale_range/2 - self.LSB)
        voltages = xp.round(voltages/self.LSB)*self.LSB
        return times, voltages

class FFTChip:
    '''
    Simulates a FOurier transform chip
    Initially, we model this as a perfect Fourier transform
    '''
    def __init__(self):
        pass

    def get_results(self, input_time, input_voltage, window_start_times:np.array, window_end_times:np.array):
        '''
        Given a voltage trace and windows over which to take the FFT, the chip returns the FFT result on each window
        The windows should be generally equally spaced
            we can exploit that to make all windows equal, then perform FFT at once on all windows
            This is much more computationally efficient
        '''
        #1. Check that the window times are valid
        if xp.any(window_start_times >= window_end_times):
            raise Exception("Start & end times are invalid. An end occurs prior to a start")
        if window_start_times.min() < input_time[0] or window_end_times.max() > input_time[-1]:
            raise Exception("Invalid windows start before signal or end after signal")
        
        #2. Split up windows so we can do all FFTs at once
        dt = float(input_time[1] - input_time[0]) #get dt of the voltage trace
        start_indices = xp.round((window_start_times - input_time[0])/dt).astype(int) #convert start times to array indices
        n_samples = int(xp.round(xp.min(window_end_times - window_start_times)/dt)) #set shortest window to be the standard. This shouldn't have much of an effect unless the windows are significantly different
        indices = start_indices[:, None] + xp.arange(n_samples) #get the evenly spaced indices. The ith row will contain the list of indices for the ith window
        segments = input_voltage[indices] #segment the input according to the windows

        #3. Get & return FFTs for each window
        spectra = xp.fft.rfft(segments, axis = 1) #get y axis (magnitudes) of the transform for each window
        frequencies = xp.fft.rfftfreq(n_samples, d = dt) #get x axis (frequencies) of the transform for each window
        return frequencies, spectra

class Analyzer:
    """
    This class analyzes the output of the FFT chip & returns distance & range values
    """
    def __init__(self, laser:Laser, medium:PropagationMedium, guard_fraction:float = 0.1, peak_method:str="max", fft_window:float=None, snr_threshold:float = None, turnaround_fit_windows:float = None):
        #laser is the laser for the system
        #medium is the medium through which the laser travels
        #guard fraction dictates how much to cut of each ramp. For example, guard_fraction of 0.1 means the beginning and end 5% of the ramp is cut off
        #Based on laser logic, we assume the wave starts at the min frequency (with an upchirp)
        #fft window is how much time to cut the analysis windows
        #   in the default mode, the fft window will simply be a single up or down chirp (half the period)
        #   the fft window defines how often range measurements are output (one range measurement per fft window)
        #   regardless of how often the range measurements are output, we need an up and down chirp to determine the velocity
        #    turnaround fit windows is how many windows to average over for the velocity point at each peak and trough of the triangle wave
        self.laser = laser
        self.medium = medium
        self.guard_fraction = guard_fraction
        self.fft_window = fft_window
        self.snr_threshold = snr_threshold
        self.turnaround_fit_windows = turnaround_fit_windows
        self.assign_peak_method(peak_method)

    def assign_peak_method(self, peak_method:str):
        #peak method
        #   - must be one of: max, rife
        #   - max: gets the frequency bin of the strongest magnitude peak
        #   - candan: performs the candan method to get the frequency
        valid_peak_methods = ["max", "candan"]
        if peak_method.lower() not in valid_peak_methods:
            raise Exception(f"Peak method invalid. Must be one of: {valid_peak_methods}")
        self.peak_method = peak_method

    def get_windows(self, adc_times):
        '''
        ADC times is the output time from the ADC in the loop
        this gets each up and down chirp as a window
        '''
        if self.laser.triangle_set == False:
            raise Exception("Laser does not have a triangle wave")
        ramp_length = self.laser.period/2 #get the ramp for the triangle wave
        trim = ramp_length*self.guard_fraction/2 #how much to trim according the guard fraction specified on initialization

        #1. pull full periods present in the waveform (full up + down chirp)
        periods_prior_to_data = int(xp.ceil((adc_times[0] - self.laser.start_time)/self.laser.period)) #get # of periods which have elapsed prior to this wave. We round up so we don't include an incomplete period
        periods_before_data_end = int(xp.floor((adc_times[-1] - self.laser.start_time)/self.laser.period)) #get total # of periods from absolute start to data end
        valid_period_starts = self.laser.start_time + xp.arange(periods_prior_to_data, periods_before_data_end)*self.laser.period #get valid start times for the periods in this signal
        if len(valid_period_starts) == 0:
            raise Exception("Signal does not contain a whole period")

        #2. Define start and end times for each upchirp and downchirp
        up_ramp_starts = valid_period_starts + trim
        up_ramp_ends = valid_period_starts + ramp_length - trim
        down_ramp_starts = valid_period_starts + ramp_length + trim
        down_ramp_ends = valid_period_starts + 2*ramp_length - trim

        #3. Get times for each up/down pair
        pair_times = (up_ramp_starts + down_ramp_ends)/2

        return up_ramp_starts, up_ramp_ends, down_ramp_starts, down_ramp_ends, pair_times

    def get_scan_windows(self, adc_times):
        '''
        Splits every up & down ramp into short windows of length fft_window (for scanning)
        Up windows are packed against the end of the up ramp & down windows against the start of the down ramp,
        so the turnaround pair (last up, first down) is as close together as possible
        turnaround pair is what we will use to get the velocity measurement (so we get 2 velocity measurements per period)
        Returns window start/end times (all up windows, then all down windows), the spectra rows of each turnaround pair & the pair times
        '''
        if self.fft_window is None:
            raise Exception("Set fft_window on the Analyzer to analyze a scan")
        ramp_length = self.laser.period/2
        trim = ramp_length*self.guard_fraction/2 #same trim as get_windows

        #1. whole periods in the signal (same as get_windows)
        first_period = int(xp.ceil((adc_times[0] - self.laser.start_time)/self.laser.period))
        last_period = int(xp.floor((adc_times[-1] - self.laser.start_time)/self.laser.period))
        period_starts = self.laser.start_time + xp.arange(first_period, last_period)*self.laser.period
        if len(period_starts) == 0:
            raise Exception("Signal does not contain a whole period")

        #2. windows that fit within each guarded ramp
        n_win = int((ramp_length - 2*trim)//self.fft_window) #windows per ramp
        if n_win < 1:
            raise Exception("fft_window is longer than the guarded ramp")
        i = xp.arange(n_win)
        up_offsets = ramp_length - trim - (n_win - i)*self.fft_window #packed against the end of the up ramp
        down_offsets = ramp_length + trim + i*self.fft_window #packed against the start of the down ramp
        up_starts = (period_starts[:, None] + up_offsets).ravel()
        down_starts = (period_starts[:, None] + down_offsets).ravel()
        up_ends, down_ends = up_starts + self.fft_window, down_starts + self.fft_window

        #3. turnaround pairs: last up window & first down window of each period (rows in the [up..., down...] spectra)
        n_periods = len(period_starts)
        pair_up_rows = xp.arange(n_periods)*n_win + (n_win - 1)
        pair_down_rows = up_starts.size + xp.arange(n_periods)*n_win
        pair_times = period_starts + ramp_length #the turnaround at mid-period

        return up_starts, up_ends, down_starts, down_ends, pair_up_rows, pair_down_rows, pair_times

    @staticmethod
    def line_at_zero(x, f, w):
        '''
        Weighted least-squares straight line
        For velocity measurement
        Used for getting velocity by averaging the beat frequency over each up and down chirp
        '''
        sw = w.sum(axis = 1)
        xm = (w*x).sum(axis = 1)/sw
        fm = (w*f).sum(axis = 1)/sw
        sxx = (w*(x - xm[:, None])**2).sum(axis = 1)
        slope = (w*(x - xm[:, None])*(f - fm[:, None])).sum(axis = 1)/sxx
        return xp.where(sw >= 2, fm - slope*xm, xp.nan)

    def analyze_scan(self, frequencies, spectra, pair_up_rows, pair_down_rows, pair_times):
        '''
        Analysis for a scan (windows from get_scan_windows)
        spectra: rows are all up windows, then all down windows; one array (1 channel) or a list (1 per channel)
        Returns, per channel:
            window_distances: single-ramp range of every window (biased by the Doppler: c*f_D/(2*n*chirp_slope))
            window_snrs: peak SNR of every window
            pair_distances, pair_velocities: Doppler-free range & velocity of each turnaround pair
        '''
        spectra_list = spectra if isinstance(spectra, list) else [spectra]
        chirp_slope = (self.laser.freq_high - self.laser.freq_low)/(self.laser.period/2)
        pair_rows = xp.concatenate([pair_up_rows, pair_down_rows]) #up rows then down rows, the layout analyze_channel expects
        window_distances, window_snrs, pair_distances, pair_velocities = [], [], [], []
        for channel_spectra in spectra_list:
            #1. single-ramp range of every window
            peaks = self.get_peak_frequencies(frequencies, channel_spectra)
            window_distances.append(C*peaks/(2*self.medium.refractive_index.n*chirp_slope))
            power = xp.abs(channel_spectra)**2
            window_snrs.append(power[:, 1:-1].max(axis = 1)/xp.median(power, axis = 1))
                        #2. range & velocity at each turnaround: fit a line to the beat frequencies of the up windows just before & the
            #   down windows just after the turnaround, extrapolate both to the turnaround (cancels the range change while the beam moves)
            n_periods = len(pair_times)
            n_win = channel_spectra.shape[0]//(2*n_periods) #windows per ramp
            n_fit = n_win if self.turnaround_fit_windows is None else min(self.turnaround_fit_windows, n_win)
            trim = (self.laser.period/2)*self.guard_fraction/2
            i = xp.arange(n_fit)
            t_up = -(trim + (n_fit - i - 0.5)*self.fft_window) #window centres relative to the turnaround
            t_down = trim + (i + 0.5)*self.fft_window
            f_up = peaks[:n_periods*n_win].reshape(n_periods, n_win)[:, -n_fit:]
            f_down = peaks[n_periods*n_win:].reshape(n_periods, n_win)[:, :n_fit]
            snr = window_snrs[-1]
            thr = 0 if self.snr_threshold is None else self.snr_threshold
            w_up = (snr[:n_periods*n_win].reshape(n_periods, n_win)[:, -n_fit:] > thr).astype(float) #ignore undetected windows
            w_down = (snr[n_periods*n_win:].reshape(n_periods, n_win)[:, :n_fit] > thr).astype(float)
            fu0, fd0 = self.line_at_zero(t_up, f_up, w_up), self.line_at_zero(t_down, f_down, w_down)
            lamda = 2*C/(self.laser.freq_low + self.laser.freq_high) #center wavelength (same as analyze_channel)
            pair_distances.append(C*((fu0 + fd0)/2)/(2*self.medium.refractive_index.n*chirp_slope))
            pair_velocities.append(lamda*(fd0 - fu0)/4)
        return window_distances, window_snrs, pair_times, pair_distances, pair_velocities

    def get_peak_frequencies(self, frequencies, spectra):
        '''
        Returns the frequency @ the max value of the Fourier transfrom
        '''
        if self.peak_method == "max":
            return self.get_peak_max(frequencies, np.abs(spectra))
        elif self.peak_method == "candan":
            return self.get_peak_candan(frequencies, spectra)

    def get_peak_max(self, frequencies, spectra):
        peak_bins = xp.argmax(spectra[:, 1:], axis = 1) + 1   #get the frequency bins @ peak for each spectra (skipping 1st bin which will have a spike if AC filtering has not been applied to the photodetector)
        return frequencies[peak_bins] #return the corresponding frequency for each spectra

    def get_peak_candan(self, frequencies, spectra):
        '''
        Implement the Candan filter from Cagatay Candan's 2015 paper
        '''
        #1. Setting up for Candan
        rows = xp.arange(spectra.shape[0]) #handle n # of up/down ramps
        k = xp.argmax(xp.abs(spectra[:, 1:-1]), axis = 1) + 1  #get the index of the max peak
        #2. Get the three complex DFT samples (peak & the 2 adjacent bins)
        lower_sample = spectra[rows, k - 1]
        mid_sample = spectra[rows, k]
        upper_sample = spectra[rows, k + 1]
        #3. Get C_N from Candan's paper
        N = 2*(spectra.shape[1] - 1) #samples/window
        C_N = xp.tan(np.pi/N)/(np.pi/N)
        #3. Calculate equation 1 from Candan (2015)
        #delta hat gives how many bins the true peak is off from the center
        delta_hat = C_N*xp.real((lower_sample - upper_sample)/(2*mid_sample - lower_sample - upper_sample))
        #4. compute and return frequencies
        bin_width = frequencies[1] - frequencies[0]
        peak_freqs = (k + delta_hat)*bin_width
        return peak_freqs

    def get_peak_snr(self, spectra, n_pairs):
        '''
        Gets SNR o FFT in each period, averaged over the up and down chirps
        '''
        power = xp.abs(spectra)**2 #get power
        snr = power[:, 1:-1].max(axis = 1)/xp.median(power, axis = 1) #get SNR
        return (snr[:n_pairs] + snr[n_pairs:])/2 #return mean SNR for each period (avg'd over up and down chirps)
    
    def analyze_channel(self, frequencies, spectra, pair_times):
        '''
        Given the frequencies, spectra & times for each up-chirp and down-chirp in a pair,
        this function outputs the final analysis vals for range & velocity

        *this was previously analyze(); we need a new analyze() to get this to work on both 1 and 2-channel systems
        '''

        #1. Get beat frequency of all windows
        peaks = self.get_peak_frequencies(frequencies, spectra)
        f_up, f_down = peaks[:len(pair_times)], peaks[len(pair_times):] #separate the up-chirps and down-chirps

        #2. Get component frequencies for range & doppler from the pair
        f_range = (f_up + f_down)/2 #take the average of the beat frequencies to eliminate the doppler shift & get the range-only beat frequency
        f_doppler = (f_down - f_up)/2 #take half the difference to get doppler-only beat frequency

        #3. Get chirp slope & center wavelength of the triangle wave
        chirp_slope = (self.laser.freq_high - self.laser.freq_low)/(self.laser.period/2)
        lamda = 2*C/(self.laser.freq_low + self.laser.freq_high) #center wavelength

        #4. convert to distance & velocity
        distances = C*f_range/(2*self.medium.refractive_index.n*chirp_slope)
        velocities = lamda*f_doppler/2   #positive = approaching
        return pair_times, distances, velocities

    def analyze(self, frequencies, spectra, pair_times):
        '''
        spectra: a single spectra array (1 channel) or a list of spectra arrays (1 per polarization channel)
        Each channel is analyzed independently
        Returns pair times & lists (1 entry per channel) of distances, velocities & peak SNRs
        '''
        spectra_list = spectra if isinstance(spectra, list) else [spectra]
        distances, velocities, snrs = [], [], []
        for channel_spectra in spectra_list:
            _, d, v = self.analyze_channel(frequencies, channel_spectra, pair_times)
            distances.append(d)
            velocities.append(v)
            snrs.append(self.get_peak_snr(channel_spectra, len(pair_times)))
        return pair_times, distances, velocities, snrs

    def get_cross_polarization(self, spectra, n_pairs):
        '''
        Estimates the cross-polarized fraction (delta) from the 2 polarization channels
            delta = SNR_cross/(SNR_co + SNR_cross), where each SNR is the beat power above the noise floor at the shared peak bin
        Assumes channel 1 is along the laser polarization & both channels get equal reference power
        Returns delta for each up/down pair (nan for a single-channel system)
        '''
        spectra_list = spectra if isinstance(spectra, list) else [spectra]
        if len(spectra_list) < 2:
            return xp.full(n_pairs, xp.nan)

        powers = [xp.abs(s)**2 for s in spectra_list]
        rows = xp.arange(powers[0].shape[0])
        k = xp.argmax((powers[0] + powers[1])[:, 1:-1], axis = 1) + 1 #shared peak bin (same beat frequency in both channels)

        def snr_above_noise(power):
            peak = power[rows, k - 1] + power[rows, k] + power[rows, k + 1] #sum 3 bins around the peak
            noise = 3*xp.median(power, axis = 1) #noise floor over the same 3 bins
            return xp.clip(peak/noise - 1, 0, None) #signal-to-noise above the floor

        snr_co, snr_cross = snr_above_noise(powers[0]), snr_above_noise(powers[1])
        delta = snr_cross/(snr_co + snr_cross)
        return (delta[:n_pairs] + delta[n_pairs:])/2 #average the up & down chirp of each pair

    def get_polarization_transform(self, spectra, n_pairs):
        '''
        Estimates the surface's polarization transform (delta, psi) from the 2 polarization channels
            ratio = S_2(k)/S_1(k) at the shared peak bin k
            delta = |ratio|^2/(1 + |ratio|^2)  (cross-polarized fraction)
            psi = arg(ratio) on the down-chirp, -arg(ratio) on the up-chirp  (co/cross relative phase)
        Assumes channel 1 is along the laser polarization & the reference is at 45 deg (equal & in phase in both channels)
        Returns delta & psi for each up/down pair (nan for a single-channel system)
        '''
        spectra_list = spectra if isinstance(spectra, list) else [spectra]
        if len(spectra_list) < 2:
            return xp.full(n_pairs, xp.nan), xp.full(n_pairs, xp.nan)

        S1, S2 = spectra_list
        rows = xp.arange(S1.shape[0])
        k = xp.argmax((xp.abs(S1)**2 + xp.abs(S2)**2)[:, 1:-1], axis = 1) + 1 #shared peak bin
        ratio = S2[rows, k]/S1[rows, k] #complex cross/co ratio for each window

        delta = xp.abs(ratio)**2/(1 + xp.abs(ratio)**2)
        delta = (delta[:n_pairs] + delta[n_pairs:])/2 #average the up & down chirp of each pair

        up, down = ratio[:n_pairs], ratio[n_pairs:]
        psi = xp.angle(xp.conj(up)/xp.abs(up) + down/xp.abs(down)) #up-chirp beat has the opposite sign, so conjugate before averaging the phases
        return delta, psi

    def get_window_polarization(self, spectra, n_up):
        '''
        Polarization transform (delta, psi) of every window from the 2 polarization channels (per-window version of get_polarization_transform)
        n_up: number of up windows (rows are all up windows, then all down windows)
        Returns delta & psi for every window (nan for a single-channel system)
        '''
        spectra_list = spectra if isinstance(spectra, list) else [spectra]
        n_rows = spectra_list[0].shape[0]
        if len(spectra_list) < 2:
            return xp.full(n_rows, xp.nan), xp.full(n_rows, xp.nan)
        S1, S2 = spectra_list
        rows = xp.arange(n_rows)
        k = xp.argmax((xp.abs(S1)**2 + xp.abs(S2)**2)[:, 1:-1], axis = 1) + 1 #shared peak bin
        ratio = S2[rows, k]/S1[rows, k] #complex cross/co ratio
        ratio[:n_up] = xp.conj(ratio[:n_up]) #the up-chirp beat has the opposite sign, so conjugate (as in get_polarization_transform)
        return xp.abs(ratio)**2/(1 + xp.abs(ratio)**2), xp.angle(ratio)

    def get_window_power(self, spectra):
        '''
        Total beat power of every window at the peak, summed over all channels (independent of polarization)
        Sums the peak bin & its 2 neighbours so a peak falling between bins isn't under-counted
        '''
        spectra_list = spectra if isinstance(spectra, list) else [spectra]
        P = sum(xp.abs(S)**2 for S in spectra_list) #total power spectrum, (n_windows, n_bins)
        rows = xp.arange(P.shape[0])
        k = xp.argmax(P[:, 1:-1], axis = 1) + 1 #same shared peak bin as get_window_polarization
        return P[rows, k - 1] + P[rows, k] + P[rows, k + 1]

class System:
    '''
    Class containing all constituent parts of a system, including:
        laser
        transmitting optical path
        Receiving optical path
        probe
    '''
    def __init__(self, laser:Laser, probe:Probe, internal_optical_path:InternalOpticalPath, photodetector:Photodetector, ADC:AnalogDigitalConverter, FFT:FFTChip, analyzer:Analyzer):
        '''
        laser: the laser for the system, should be of type Laser
        probe: the optical probe for the system
        internal_optical_path
        photodetector: the photodetector for the system
        ADC: analog to digital converter used by the system
        FFT: The FFTChip used by the system
        '''
        self.laser = laser 
        self.probe = probe
        self.internal_optical_path = internal_optical_path
        self.photodetector = photodetector
        self.ADC = ADC
        self.fft_chip = FFT
        self.analyzer = analyzer

    def set_waveform(self, lamda_low, lamda_high, period, start_time, nonlinearity:float = 0):
        self.laser.set_triangle_chirp(lamda_low = lamda_low, lamda_high = lamda_high, period = period, start_time = 0, nonlinearity = nonlinearity)

    def run(self, surface:FlatSquareSurface, medium:PropagationMedium, start_time:float, end_time:float, dt:float, scanner:Scanner = None):
        if scanner is not None and not scanner.scan_set: #set the scanner if it has not yet been set
            scanner.set_scan(start_time = start_time)
        scan_analysis = scanner is not None and self.analyzer.fft_window is not None
        laser_out = self.laser.generate_triangle_wave(start_time = start_time, end_time = end_time, dt = dt) #get laser output
        probe_out = self.internal_optical_path.propagate(laser_out) #get probe output
        surface_light, surface_ref_light, collected_light, distance = self.probe.get_backscatter(scene = surface, emitted_light = probe_out, medium = medium, scanner = scanner) #get the backscatter
        interference_signal = self.internal_optical_path.interfere(collected_light) #interfere probe & reference
        interference_signals = [interference_signal] if self.internal_optical_path.polarization_channels == False else interference_signal
        spectra_list = []
        for i, interference_signal in enumerate(interference_signals):
            photodetector_out = self.photodetector.convert_signal(interference_signal) #Send the signal through the photodetector & get output voltages
            ADC_times, ADC_voltages = self.ADC.get_signal(input_times = interference_signal.time, input_voltages = photodetector_out) #convert analog signal to digital
            if i == 0: #split up the windows for analysis (short windows when scanning)
                if scan_analysis == False:
                    up_starts, up_ends, down_starts, down_ends, pair_times = self.analyzer.get_windows(ADC_times)
                else:
                    up_starts, up_ends, down_starts, down_ends, pair_up_rows, pair_down_rows, pair_times = self.analyzer.get_scan_windows(ADC_times)
            #perform the FFT
            frequencies, spectra = self.fft_chip.get_results(input_time = ADC_times, 
                                                input_voltage = ADC_voltages, 
                                                window_start_times = np.concatenate([up_starts, down_starts]),
                                                window_end_times = np.concatenate([up_ends, down_ends]))
            spectra_list.append(spectra)

        if scan_analysis: #scan: one point per FFT window
            return self.get_point_cloud(frequencies, spectra_list, scanner, medium, up_starts, up_ends, down_starts, down_ends, pair_up_rows, pair_down_rows, pair_times)
        time, dist, velo, snr = self.analyzer.analyze(frequencies, spectra_list, pair_times)
        cross_pol = self.analyzer.get_polarization_transform(spectra_list, len(pair_times)) #get the cross polarization (only returns something for a 2-channel system)
        if xp == cp:
            to_np = lambda a: cp.asnumpy(a) if isinstance(a, cp.ndarray) else a
            time = to_np(time)
            cross_pol = to_np(cross_pol)
            dist, velo, snr = [to_np(a) for a in dist], [to_np(a) for a in velo], [to_np(a) for a in snr]
        if len(dist) == 1:
            return time, dist[0], velo[0]
        return time, dist, velo, snr, cross_pol

    def run_chunked(self, scene, medium, start_time, end_time, dt_light, scanner, chunk_dt, chirp_period, time_col="time (ms)", merge_channels:bool = False, on_chunk = None):
        '''
        Same as run(), but splits [start_time, end_time) into chunks to limit memory.

        chunk_dt     : requested chunk length (s); rounded to a whole number of chirp periods
        chirp_period : chirp period (s); each chunk is padded by one period on both sides
        time_col     : point-cloud column with each point's absolute FFT-window start time;
                       rows are kept only if this falls inside the chunk [t0, t1)
        if merge_channels is True we run merge_channels after each point cloud to get output like that from our SiLC system in the lab
        '''
        # chunk boundaries on the chirp grid
        chunk_dt = max(1, round(chunk_dt/chirp_period))*chirp_period
        n_chunks = int(np.ceil((end_time - start_time)/chunk_dt))

        # set the scan once so it's continuous across chunks
        scanner.set_scan(start_time=start_time)

        point_clouds = []
        for i in range(n_chunks):
            t0 = start_time + i*chunk_dt
            t1 = min(t0 + chunk_dt, end_time)

            # padded run so windows straddling the chunk edges are complete
            points, _ = self.run(surface=scene, medium=medium,
                                 start_time=t0 - chirp_period, end_time=t1 + chirp_period,
                                 dt=dt_light, scanner=scanner)
            if merge_channels == True:
                points = self.merge_channels(points, scanner)
            # keep only this chunk's windows (each point lands in exactly one chunk)
            keep = (points[time_col]*1e-3 >= t0) & (points[time_col]*1e-3 < t1)
            point_clouds.append(points[keep])
            if on_chunk is not None: #e.g. ROSWriter.write_chunk: send this chunk out as it's computed
                on_chunk(points[keep], t0, t1)
            cp.get_default_memory_pool().free_all_blocks()  # IFree up the GPU once this chunk is done

        return pd.concat(point_clouds, ignore_index=True)

    def get_point_cloud(self, frequencies, spectra_list, scanner, medium, up_starts, up_ends, down_starts, down_ends, pair_up_rows, pair_down_rows, pair_times):
        '''
        Turns the scan windows into a point cloud: one point per FFT window (single-ramp range),
        plus a Doppler-free (range, velocity) at each turnaround pair
        Each point has: range (Doppler-corrected where a velocity was measured), velocity (only on the turnaround-pair windows, else nan),
        polarization transform (delta, psi; nan for a single-channel system) & 3D position
        Returns (points, pairs) DataFrames; with 2 polarization channels, each row has its channel number
        '''
        self.last_frequencies, self.last_spectra = frequencies, spectra_list #for debugging only; keep the spectra in the point cloud
        to_np = lambda a: cp.asnumpy(a) if isinstance(a, cp.ndarray) else np.asarray(a)
        window_d, window_snr, pair_times, pair_d, pair_v = self.analyzer.analyze_scan(frequencies, spectra_list, pair_up_rows, pair_down_rows, pair_times)
        centers = to_np((xp.concatenate([up_starts, down_starts]) + xp.concatenate([up_ends, down_ends]))/2)
        ramp = np.where(np.arange(centers.size) < len(up_starts), "up", "down")
        n = medium.refractive_index.n
        delta, psi = (to_np(a) for a in self.analyzer.get_window_polarization(spectra_list, len(up_starts)))
        chirp_slope = (self.laser.freq_high - self.laser.freq_low)/(self.laser.period/2)
        lamda = 2*C/(self.laser.freq_low + self.laser.freq_high) #center wavelength
        
        #get parameters for determining returned intensity
        power = to_np(self.analyzer.get_window_power(spectra_list))
        thr = -np.inf if self.analyzer.snr_threshold is None else self.analyzer.snr_threshold
        up_rows, down_rows = to_np(pair_up_rows), to_np(pair_down_rows)
        points, pairs = [], []
        for ch, (dist, snr, pair_dist, pair_velo) in enumerate(zip(window_d, window_snr, pair_d, pair_v)):
            dist, snr, pair_dist, pair_velo = to_np(dist), to_np(snr), to_np(pair_dist), to_np(pair_velo)
            pair_snr = np.minimum(snr[up_rows], snr[down_rows]) #a pair needs both windows detected
            good = np.isfinite(pair_velo) & (pair_snr > thr)

            #velocity only at the measurement: the two windows of each detected turnaround pair; nan everywhere else
            velo = np.full(centers.size, np.nan)
            velo[up_rows[good]] = pair_velo[good]
            velo[down_rows[good]] = pair_velo[good]

            #remove the single-ramp Doppler bias where a velocity was measured: up windows read short, down windows long, by c*v/(n*lamda*chirp_slope)
            dR = np.nan_to_num(C*velo/(n*lamda*chirp_slope))
            dist_corr = np.where(ramp == "up", dist + dR, dist - dR)

            #get the returned intensity from the determined power
            intensity = power*(self.probe.optics.beam_radius(dist_corr)/self.probe.optics.waist_radius)**2
            
            #3D position: the light in each window left the scanner one round trip earlier
            t_emit = centers - 2*n*dist_corr/C
            direction = scanner.get_direction(t_emit)
            direction = direction/np.linalg.norm(direction, axis = 1, keepdims = True)
            xyz = scanner.location + dist_corr[:, None]*direction
            v_vec = -velo[:, None]*direction #line-of-sight velocity vector (nan where no velocity was measured)
            points.append(pd.DataFrame({"channel": ch, "row": np.arange(centers.size), "time (ms)": centers*1e3, "ramp": ramp,
                                        "d raw (m)": dist, "d (m)": dist_corr, "v (m/s)": velo, "delta": delta, "psi (rad)": psi, "snr": snr,
                                        "x (m)": xyz[:, 0], "y (m)": xyz[:, 1], "z (m)": xyz[:, 2], "power": power,
                                        "vx (m/s)": v_vec[:, 0], "vy (m/s)": v_vec[:, 1], "vz (m/s)": v_vec[:, 2], "intensity": intensity}))
            pairs.append(pd.DataFrame({"channel": ch, "time (ms)": to_np(pair_times)*1e3, "d (m)": pair_dist, "v (m/s)": pair_velo, "snr": pair_snr}))
        points = pd.concat(points, ignore_index = True).sort_values(["channel", "time (ms)"], ignore_index = True)
        pairs = pd.concat(pairs, ignore_index = True)
        if self.analyzer.snr_threshold is not None: #keep only windows with a detected return
            points = points[points["snr"] > self.analyzer.snr_threshold].reset_index(drop = True)
            pairs = pairs[pairs["snr"] > self.analyzer.snr_threshold].reset_index(drop = True)
        return points, pairs

    def merge_channels(self, points, scanner):
        '''
        Merge the 2 channels to get an output like that we see from the SiLC system in the lab
        '''
        to_np = lambda a: cp.asnumpy(a) if isinstance(a, cp.ndarray) else np.asarray(a)
        P = [np.abs(to_np(s))**2 for s in self.last_spectra] #power spectrum of each channel, (n_windows, n_bins)
        k = np.argmax(sum(P)[:, 1:-1], axis = 1) + 1 #shared peak bin of each window
        r = np.arange(len(k))

        #one row per window: the channel with the higher SNR
        best = points.sort_values("snr", ascending = False).drop_duplicates("row").sort_values("time (ms)")
        rows = best["row"].to_numpy()
        cols = ["time (ms)", "x (m)", "y (m)", "z (m)", "d (m)", "v (m/s)"]
        merged = best[cols].reset_index(drop = True)
        names = ["power ch1 (co)", "power ch2 (cross)"]
        for ch, Pc in enumerate(P):
            merged[names[ch] if ch < 2 else f"power ch{ch + 1}"] = (Pc[r, k - 1] + Pc[r, k] + Pc[r, k + 1])[rows]
        for c in ["delta", "psi (rad)", "snr"]:
            merged[c] = best[c].to_numpy()

        #beam angles when the light left the scanner (one round trip before the window, as in get_point_cloud)
        n = self.analyzer.medium.refractive_index.n
        t_emit = merged["time (ms)"].to_numpy()*1e-3 - 2*n*merged["d (m)"].to_numpy()/C
        if isinstance(scanner, CompositeScanner):
            azimuth, elevation = scanner.inner.get_angle(t_emit), scanner.outer.get_angle(t_emit)
        else:
            azimuth, elevation = scanner.get_angle(t_emit), np.zeros_like(t_emit)
        merged["azimuth (deg)"] = np.degrees(azimuth)
        merged["elevation (deg)"] = np.degrees(elevation)
        return merged

    def write_report(self, time, dist, velo, real_dist, real_velo, snr = None, cross_pol = None, print_results:bool=True):
        '''
        New report works with 1 and 2-channel system
        '''
        dists = dist if isinstance(dist, list) else [dist]
        velos = velo if isinstance(velo, list) else [velo]
        snrs = snr if isinstance(snr, list) else [snr]*len(dists)
        two_channel = len(dists) > 1

        results_dict = {"time (ms)": time*10**3}
        for i, (d, v, s) in enumerate(zip(dists, velos, snrs)):
            tag = f" ch{i + 1}" if two_channel else "" #label columns by channel only for the 2-channel system
            results_dict[f"d{tag} (m)"] = d
            results_dict[f"v{tag} (mm/s)"] = v*10**3
            results_dict[f"d{tag} % err"] = 100*np.abs((d - real_dist)/real_dist)
            results_dict[f"v{tag} % err"] = 100*np.abs((v*10**3 - real_velo)/real_velo)
            if s is not None:
                results_dict[f"SNR{tag}"] = s
        if cross_pol is not None:
            delta, psi = cross_pol
            results_dict["pol transform"] = [(round(float(d), 3), round(float(p), 3)) for d, p in zip(delta, psi)]

        results = pd.DataFrame(results_dict)
        if print_results == True:
            print(f"========\nReal Values:\n\nd = {real_dist} (m)\nv = {real_velo} (mm/s)\n========")
            print("Results:\n")
            print(results.to_string()) #to_string prints every column instead of truncating
        return results