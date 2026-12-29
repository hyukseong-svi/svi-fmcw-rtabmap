# FMCW UPDATES
'''
# FMCW UPDATES
ROSWriter: puts FMCW point-cloud chunks into ROS 2, either into a bag file or published live

Each chunk becomes:
  <topic> (default /fmcw/points)  sensor_msgs/PointCloud2 in the sensor frame
                                  fields: x y z range velocity power_co power_cross delta psi snr azimuth elevation t_offset (float32)
  /tf                             tf2_msgs/TFMessage: world_frame -> sensor_frame (the sensor pose)
  /clock                          rosgraph_msgs/Clock: sim time
Input chunks use the merged point-cloud columns from System.merge_channels (world frame, "time (ms)" in scan time)

Needs ROS 2 Humble's Python libraries: source /opt/ros/humble/setup.bash (outside conda), or run inside Isaac Sim
ROS is imported only when a ROSWriter is created, so importing this module never breaks non-ROS code

Usage:
    writer = ROSWriter(mode = "bag", path = "~/bags/test")   #or mode = "live"
    writer.set_pose(sensor_position, R, scan_start_time)
    writer.write_chunk(points, t0, t1)                     #or System.run_chunked(..., on_chunk = writer.write_chunk)
    writer.close()
    table = ROSWriter.read("~/bags/test")                  #check what was written
'''
import os
import shutil
import numpy as np

#merged point-cloud column -> PointCloud2 field (x, y, z are converted to the sensor frame separately)
FIELDS = [("d (m)", "range"), ("v (m/s)", "velocity"), ("power ch1 (co)", "power_co"), ("power ch2 (cross)", "power_cross"),
          ("delta", "delta"), ("psi (rad)", "psi"), ("snr", "snr"), ("azimuth (deg)", "azimuth"), ("elevation (deg)", "elevation")]
TYPES = {"points": "sensor_msgs/msg/PointCloud2", "/tf": "tf2_msgs/msg/TFMessage", "/clock": "rosgraph_msgs/msg/Clock"}

# FMCW UPDATES
class ROSWriter:
    def __init__(self, mode:str = "bag", path:str = None, topic:str = "/fmcw/points", world_frame:str = "world",
                 sensor_frame:str = "fmcw_lidar", storage:str = "mcap", overwrite:bool = True):
        '''
        mode: "bag" writes a bag folder at path; "live" publishes on ROS 2 (record it with ros2 bag record)
        storage: "mcap" (needs ros-humble-rosbag2-storage-mcap) or "sqlite3" (Humble's default)
        '''
        if mode not in ("bag", "live"):
            raise ValueError("mode must be 'bag' or 'live'")
        self.mode, self.topic = mode, topic
        self.world_frame, self.sensor_frame = world_frame, sensor_frame
        self.n_chunks = 0
        self._import_ros()
        if mode == "bag":
            if path is None:
                raise ValueError("bag mode needs a path")
            self.path = os.path.expanduser(path)
            if os.path.exists(self.path):
                if not overwrite:
                    raise FileExistsError(self.path)
                shutil.rmtree(self.path)
            import rosbag2_py
            self.bag = rosbag2_py.SequentialWriter()
            self.bag.open(rosbag2_py.StorageOptions(uri = self.path, storage_id = storage), rosbag2_py.ConverterOptions("cdr", "cdr"))
            for name, msgtype in [(topic, TYPES["points"]), ("/tf", TYPES["/tf"]), ("/clock", TYPES["/clock"])]:
                self.bag.create_topic(rosbag2_py.TopicMetadata(name = name, type = msgtype, serialization_format = "cdr"))
        else:
            import rclpy
            if not rclpy.ok():
                rclpy.init()
# FMCW UPDATES
            self.node = rclpy.create_node("fmcw_lidar")
            self.pubs = {topic: self.node.create_publisher(self.PointCloud2, topic, 10),
                         "/tf": self.node.create_publisher(self.TFMessage, "/tf", 10),
                         "/clock": self.node.create_publisher(self.Clock, "/clock", 10)}
        self.set_pose(np.zeros(3), np.eye(3), 0.0)

    def _import_ros(self):
        try:
            from builtin_interfaces.msg import Time
            from sensor_msgs.msg import PointCloud2, PointField
            from geometry_msgs.msg import TransformStamped
            from tf2_msgs.msg import TFMessage
            from rosgraph_msgs.msg import Clock
            from rclpy.serialization import serialize_message
        except ImportError as e:
            raise ImportError("ROS 2 libraries not found: run `source /opt/ros/humble/setup.bash` (outside conda) "
                              "or use this inside Isaac Sim") from e
        self.Time, self.PointCloud2, self.PointField = Time, PointCloud2, PointField
        self.TransformStamped, self.TFMessage, self.Clock = TransformStamped, TFMessage, Clock
        self.serialize = serialize_message

    #================
    #writing
    def set_pose(self, sensor_position, R, scan_start_time:float):
        '''
        Sensor pose for the next chunks
        sensor_position: (3,) world position (m); R: 3x3 rotation, sensor (body FLU) -> world
        scan_start_time: sim time (s) at scan time 0, added to every chunk's time
        '''
        self.s = np.asarray(sensor_position, float)
        self.R = np.asarray(R, float)
        self.t_start = float(scan_start_time)

    def write_chunk(self, points, t0:float, t1:float = None):
        '''
        One chunk -> one PointCloud2 (+ /tf, /clock). Matches System.run_chunked's on_chunk(points, t0, t1)
        points: DataFrame with the merged columns (world frame); t0: chunk start in scan time (s)
        '''
        if len(points) == 0:
            return
        t_msg = self.t_start + t0
        p_w = points[["x (m)", "y (m)", "z (m)"]].to_numpy(float)
        p_s = (p_w - self.s) @ self.R #world -> sensor frame: p_s = R^T (p_w - s)
        cols = {"x": p_s[:, 0], "y": p_s[:, 1], "z": p_s[:, 2]}
        for c, name in FIELDS:
            cols[name] = points[c].to_numpy(float) if c in points else np.full(len(points), np.nan)
        cols["t_offset"] = points["time (ms)"].to_numpy(float)*1e-3 - t0 #seconds after the message stamp

        stamp = self._stamp(t_msg)
        msgs = [("/clock", self.Clock(clock = stamp)), ("/tf", self._tf(stamp)), (self.topic, self._cloud(stamp, cols))]
        for topic, msg in msgs:
            if self.mode == "bag":
                self.bag.write(topic, self.serialize(msg), int(round(t_msg*1e9)))
            else:
                self.pubs[topic].publish(msg)
        self.n_chunks += 1

    def close(self):
        if self.mode == "bag":
            del self.bag #finishes the file
            print(f"ROSWriter: {self.n_chunks} chunks written to {self.path}")
        else:
            self.node.destroy_node()

    #================
    #message building
    def _stamp(self, t):
        sec = int(np.floor(t))
        return self.Time(sec = sec, nanosec = int(round((t - sec)*1e9)) % 1_000_000_000)

    def _cloud(self, stamp, cols):
        names = list(cols)
        data = np.stack([cols[n] for n in names], axis = 1).astype(np.float32)
        msg = self.PointCloud2()
        msg.header.stamp, msg.header.frame_id = stamp, self.sensor_frame
        msg.height, msg.width = 1, data.shape[0]
        msg.fields = [self.PointField(name = n, offset = 4*i, datatype = self.PointField.FLOAT32, count = 1) for i, n in enumerate(names)]
        msg.is_bigendian = False
        msg.point_step = 4*len(names)
        msg.row_step = msg.point_step*msg.width
        msg.is_dense = False #NaN velocities
        msg.data = data.tobytes()
        return msg

    def _tf(self, stamp):
        tf = self.TransformStamped()
        tf.header.stamp, tf.header.frame_id, tf.child_frame_id = stamp, self.world_frame, self.sensor_frame
        tf.transform.translation.x, tf.transform.translation.y, tf.transform.translation.z = (float(v) for v in self.s)
        q = tf.transform.rotation
        q.x, q.y, q.z, q.w = quat_from_matrix(self.R)
        return self.TFMessage(transforms = [tf])

    #================
    #reading back (for checks)
    @staticmethod
# FMCW UPDATES
    def read(path, topic:str = "/fmcw/points", storage:str = "mcap"):
        '''
        Every point in the bag as one table (pandas if available, else a dict of arrays),
        plus a "stamp" column with each message's time (s). Points stay in the sensor frame
        '''
        import rosbag2_py
        from rclpy.serialization import deserialize_message
        from sensor_msgs.msg import PointCloud2
        reader = rosbag2_py.SequentialReader()
        reader.open(rosbag2_py.StorageOptions(uri = os.path.expanduser(path), storage_id = storage), rosbag2_py.ConverterOptions("cdr", "cdr"))
        blocks, names = [], None
        while reader.has_next():
            name, data, _ = reader.read_next()
            if name != topic:
                continue
            m = deserialize_message(data, PointCloud2)
            names = [f.name for f in m.fields]
            arr = np.frombuffer(bytes(m.data), np.float32).reshape(m.width, len(names)) #every field is float32, packed in order
            stamp = m.header.stamp.sec + m.header.stamp.nanosec*1e-9
            blocks.append(np.column_stack([arr, np.full(m.width, stamp)]))
        if not blocks:
            raise ValueError(f"No {topic} messages in {path}")
        table = np.vstack(blocks)
        cols = names + ["stamp"]
        try:
            import pandas as pd
            return pd.DataFrame(table, columns = cols)
        except ImportError:
            return {c: table[:, i] for i, c in enumerate(cols)}

    @staticmethod
    def inspect(path, storage:str = "mcap", examples:int = 1):
        '''
        Everything in a bag: each topic's type, message count & time span, the frame tree from /tf,
        and the first `examples` messages of each topic (deserialized) to look at
        '''
        import rosbag2_py
        from rclpy.serialization import deserialize_message
        from rosidl_runtime_py.utilities import get_message
        reader = rosbag2_py.SequentialReader()
        reader.open(rosbag2_py.StorageOptions(uri = os.path.expanduser(path), storage_id = storage), rosbag2_py.ConverterOptions("cdr", "cdr"))
        types = {t.name: t.type for t in reader.get_all_topics_and_types()}
        info = {name: {"type": tp, "count": 0, "first": None, "last": None, "examples": []} for name, tp in types.items()}
        frames = set() #(parent, child) pairs seen on /tf
        while reader.has_next():
            name, data, t = reader.read_next()
            d = info[name]
            d["count"] += 1
            d["first"] = t if d["first"] is None else d["first"]
            d["last"] = t
            is_tf = types[name] == "tf2_msgs/msg/TFMessage"
            if len(d["examples"]) < examples or is_tf:
                msg = deserialize_message(data, get_message(types[name]))
                if len(d["examples"]) < examples:
                    d["examples"].append(msg)
                if is_tf:
                    frames |= {(tf.header.frame_id, tf.child_frame_id) for tf in msg.transforms}
        for name, d in info.items():
            span = f"t = {d['first']*1e-9:.3f} to {d['last']*1e-9:.3f} s" if d["count"] else "empty"
            print(f"{name:20s} {d['type']:32s} {d['count']:6d} msgs   {span}")
        print("frames (parent -> child):", ", ".join(f"{p} -> {c}" for p, c in sorted(frames)) or "none")
        info["frames"] = frames
        return info

def quat_from_matrix(R):
    '''Unit quaternion (x, y, z, w) of a rotation matrix (standard trace-based conversion)'''
    R = np.asarray(R, float)
    tr = np.trace(R)
    if tr > 0:
        S = 2*np.sqrt(tr + 1)
        return float((R[2, 1] - R[1, 2])/S), float((R[0, 2] - R[2, 0])/S), float((R[1, 0] - R[0, 1])/S), float(0.25*S)
    i = int(np.argmax(np.diag(R)))
    j, k = (i + 1) % 3, (i + 2) % 3
    S = 2*np.sqrt(1 + R[i, i] - R[j, j] - R[k, k])
    q = np.zeros(4)
    q[i] = 0.25*S
    q[j] = (R[j, i] + R[i, j])/S
    q[k] = (R[k, i] + R[i, k])/S
    q[3] = (R[k, j] - R[j, k])/S
    return tuple(float(v) for v in q)
