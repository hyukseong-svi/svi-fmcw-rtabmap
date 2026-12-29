#!/usr/bin/env python3
# FMCW UPDATES

import math
import os
import struct
import time

import rclpy
from rclpy.node import Node
from rclpy.qos import QoSProfile, ReliabilityPolicy
from sensor_msgs.msg import Image, CameraInfo, PointCloud2


class SavePointCloudWhenIdle(Node):
    def __init__(self):
        super().__init__('save_point_cloud_when_idle')

        idle_timeout = float(self.declare_parameter('idle_timeout', 10.0).value)
        output_path = os.path.expanduser(
            str(self.declare_parameter(
                'output_path',
                '~/Documents/isaac_sim_final_point_cloud.pcd').value)
        )
        cloud_topic = str(self.declare_parameter(
            'cloud_topic', '/final_cloud_map').value)

        rgb_topic = str(self.declare_parameter(
            'rgb_topic', '/drone1/camera/color/image_raw').value)
        depth_topic = str(self.declare_parameter(
            'depth_topic', '/drone1/camera/depth').value)
        camera_info_topic = str(self.declare_parameter(
            'camera_info_topic', '/drone1/camera/color/camera_info').value)
        lidar_topic = str(self.declare_parameter(
            'lidar_topic', '/drone1/lidar/pointcloud').value)
        imu_topic = str(self.declare_parameter(
            'imu_topic', '/drone1/sensors/imu').value)

        self.output_path = output_path
        self.last_sensor_time = None
        self.latest_cloud = None
        self.saved = False

        sensor_qos = QoSProfile(
            depth=10,
            reliability=ReliabilityPolicy.BEST_EFFORT,
        )
        cloud_qos = QoSProfile(
            depth=1,
            reliability=ReliabilityPolicy.BEST_EFFORT,
        )

        self.create_subscription(
            PointCloud2, lidar_topic, self.sensor_callback, sensor_qos)
        self.create_subscription(
            Image, rgb_topic, self.sensor_callback, sensor_qos)
        self.create_subscription(
            Image, depth_topic, self.sensor_callback, sensor_qos)
        self.create_subscription(
            CameraInfo, camera_info_topic, self.sensor_callback, sensor_qos)
        from sensor_msgs.msg import Imu
        self.create_subscription(
            Imu, imu_topic, self.sensor_callback, sensor_qos)

        self.create_subscription(
            PointCloud2, cloud_topic, self.cloud_callback, cloud_qos)
        self.create_timer(0.5, self.check_idle)

        self.get_logger().info(
            'Will save %s after %.1f seconds without sensor data'
            % (output_path, idle_timeout))
        self.idle_timeout = idle_timeout

    def sensor_callback(self, _msg):
        self.last_sensor_time = time.monotonic()

    def cloud_callback(self, msg):
        self.latest_cloud = msg

    def check_idle(self):
        if self.saved or self.last_sensor_time is None:
            return

        elapsed = time.monotonic() - self.last_sensor_time
        if elapsed >= self.idle_timeout:
            if self.latest_cloud is None:
                self.get_logger().warning(
                    'No final point cloud was received before sensor input stopped')
            else:
                self.save_pcd(self.latest_cloud)
            self.saved = True
            self.get_logger().info(
                'No sensor data received for %.1f seconds; shutting down'
                % elapsed)
            rclpy.shutdown()

    def save_pcd(self, cloud):
        fields = {field.name: field for field in cloud.fields}
        if not all(name in fields for name in ('x', 'y', 'z')):
            self.get_logger().error(
                'Cloud has no x/y/z fields: %s' % ', '.join(fields))
            return

        datatype_info = {
            1: (1, 'I'),
            2: (1, 'U'),
            3: (2, 'I'),
            4: (2, 'U'),
            5: (4, 'I'),
            6: (4, 'U'),
            7: (4, 'F'),
            8: (8, 'F'),
        }
        field_layout = []
        for field in cloud.fields:
            info = datatype_info.get(field.datatype)
            if info is None or field.count < 1:
                self.get_logger().error(
                    'Unsupported PointCloud2 field: %s (datatype=%d, count=%d)'
                    % (field.name, field.datatype, field.count))
                return
            size, field_type = info
            field_size = size * field.count
            if field.offset + field_size > cloud.point_step:
                self.get_logger().error(
                    'PointCloud2 field exceeds point_step: %s' % field.name)
                return
            field_layout.append((field, size, field_type, field_size))

        if len(fields) != len(cloud.fields):
            self.get_logger().error(
                'PointCloud2 contains duplicate field names')
            return

        endian = '>' if cloud.is_bigendian else '<'

        def iter_finite_points():
            for row in range(cloud.height):
                for column in range(cloud.width):
                    start = row * cloud.row_step + column * cloud.point_step
                    if start + cloud.point_step > len(cloud.data):
                        continue
                    try:
                        x = self.read_float(
                            cloud.data, start + fields['x'].offset,
                            fields['x'].datatype, endian)
                        y = self.read_float(
                            cloud.data, start + fields['y'].offset,
                            fields['y'].datatype, endian)
                        z = self.read_float(
                            cloud.data, start + fields['z'].offset,
                            fields['z'].datatype, endian)
                    except (struct.error, ValueError):
                        continue

                    if not (math.isfinite(x) and math.isfinite(y) and math.isfinite(z)):
                        continue

                    yield start

        point_count = sum(1 for _ in iter_finite_points())
        if not point_count:
            self.get_logger().warn('No finite points found in the final cloud')
            return

        os.makedirs(os.path.dirname(self.output_path) or '.', exist_ok=True)
        with open(self.output_path, 'wb') as pcd:
            header = [
                '# .PCD v0.7 - Point Cloud Data file format',
                'VERSION 0.7',
                'FIELDS %s' % ' '.join(field.name for field, _, _, _ in field_layout),
                'SIZE %s' % ' '.join(str(size) for _, size, _, _ in field_layout),
                'TYPE %s' % ' '.join(field_type for _, _, field_type, _ in field_layout),
                'COUNT %s' % ' '.join(str(field.count) for field, _, _, _ in field_layout),
                'WIDTH %d' % point_count,
                'HEIGHT 1',
                'VIEWPOINT 0 0 0 1 0 0 0',
                'POINTS %d' % point_count,
                'DATA binary',
            ]
            pcd.write(('\n'.join(header) + '\n').encode('ascii'))
            for start in iter_finite_points():
                for field, size, _, field_size in field_layout:
                    value = bytes(cloud.data[
                        start + field.offset:start + field.offset + field_size])
                    if cloud.is_bigendian and size > 1:
                        value = b''.join(
                            value[i:i + size][::-1]
                            for i in range(0, field_size, size))
                    pcd.write(value)

        self.get_logger().info(
            'Saved %d points with %d fields to %s' % (
                point_count, len(field_layout), self.output_path))

    @staticmethod
    def read_float(data, offset, datatype, endian):
        if datatype == 1:
            return float(struct.unpack_from(endian + 'b', data, offset)[0])
        if datatype == 2:
            return float(struct.unpack_from(endian + 'B', data, offset)[0])
        if datatype == 3:
            return float(struct.unpack_from(endian + 'h', data, offset)[0])
        if datatype == 4:
            return float(struct.unpack_from(endian + 'H', data, offset)[0])
        if datatype == 5:
            return float(struct.unpack_from(endian + 'i', data, offset)[0])
        if datatype == 6:
            return float(struct.unpack_from(endian + 'I', data, offset)[0])
        if datatype == 7:
            return struct.unpack_from(endian + 'f', data, offset)[0]
        if datatype == 8:
            return struct.unpack_from(endian + 'd', data, offset)[0]
        raise ValueError('Unsupported PointCloud2 datatype')


def main(args=None):
    rclpy.init(args=args)
    node = SavePointCloudWhenIdle()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        if rclpy.ok():
            rclpy.shutdown()


if __name__ == '__main__':
    main()
