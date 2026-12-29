#!/usr/bin/env python3
# FMCW UPDATES

import os
import queue
import threading

import rclpy
from rclpy.node import Node
from rclpy.qos import QoSProfile, ReliabilityPolicy
from rclpy.serialization import deserialize_message
from rosbag2_py import ConverterOptions, SequentialReader, StorageOptions
from sensor_msgs.msg import PointCloud2


FIELD_TYPES = {
    1: (1, 'I'),
    2: (1, 'U'),
    3: (2, 'I'),
    4: (2, 'U'),
    5: (4, 'I'),
    6: (4, 'U'),
    7: (4, 'F'),
    8: (8, 'F'),
}

REQUIRED_FMCW_FIELDS = {
    'radial_velocity',
    'co_polarization',
    'cross_polarization',
    'CPR',
    'time',
}


class SaveFmcwScansToPcd(Node):
    def __init__(self):
        super().__init__('save_fmcw_scans_to_pcd')

        cloud_topic = str(
            self.declare_parameter('cloud_topic', '/fmcw/points').value)
        self.cloud_topic = cloud_topic
        self.mcap_path = os.path.expanduser(str(
            self.declare_parameter('mcap_path', '').value))
        self.output_dir = os.path.expanduser(str(
            self.declare_parameter(
                'output_dir', '~/Documents/fmcw_scan_pcd').value))
        os.makedirs(self.output_dir, exist_ok=True)
        self.next_index = 0
        self.saved_count = 0
        self.failed_count = 0
        self.scan_queue = queue.Queue()
        self.writer_stopped = False
        self.writer_thread = threading.Thread(
            target=self.write_queued_scans, daemon=True)
        self.writer_thread.start()

        if self.mcap_path:
            self.get_logger().info(
                'Extracting all %s scans from %s to %s' %
                (cloud_topic, self.mcap_path, self.output_dir))
        else:
            qos = QoSProfile(
                depth=10, reliability=ReliabilityPolicy.BEST_EFFORT)
            self.create_subscription(
                PointCloud2, cloud_topic, self.queue_scan, qos)
            self.get_logger().info(
                'Saving each raw scan from %s to %s' %
                (cloud_topic, self.output_dir))

    def queue_scan(self, cloud):
        self.scan_queue.put(cloud)

    def write_queued_scans(self):
        while True:
            cloud = self.scan_queue.get()
            try:
                if cloud is None:
                    return
                try:
                    if self.save_scan(cloud):
                        self.saved_count += 1
                    else:
                        self.failed_count += 1
                except ValueError as error:
                    self.failed_count += 1
                    self.get_logger().error(
                        'Could not serialize FMCW scan: %s' % error)
            finally:
                self.scan_queue.task_done()

    def stop_saving(self):
        if self.writer_stopped:
            return
        self.scan_queue.put(None)
        self.writer_thread.join()
        self.writer_stopped = True

    def read_mcap(self):
        reader = SequentialReader()
        reader.open(
            StorageOptions(uri=self.mcap_path, storage_id='mcap'),
            ConverterOptions(
                input_serialization_format='cdr',
                output_serialization_format='cdr',
            ),
        )
        topic_types = {
            topic.name: topic.type
            for topic in reader.get_all_topics_and_types()
        }
        message_type = topic_types.get(self.cloud_topic)
        if message_type != 'sensor_msgs/msg/PointCloud2':
            raise RuntimeError(
                'Expected %s to contain sensor_msgs/msg/PointCloud2, got %s'
                % (self.cloud_topic, message_type))

        scan_count = 0
        while reader.has_next():
            topic, serialized_message, _ = reader.read_next()
            if topic == self.cloud_topic:
                self.scan_queue.put(
                    deserialize_message(serialized_message, PointCloud2))
                scan_count += 1
        return scan_count

    def save_scan(self, cloud):
        try:
            fields = self.validate_cloud(cloud)
        except ValueError as error:
            self.get_logger().error('Cannot save FMCW scan: %s' % error)
            return False

        stamp = cloud.header.stamp
        while True:
            filename = 'scan_%06d_%d_%09d.pcd' % (
                self.next_index, stamp.sec, stamp.nanosec)
            path = os.path.join(self.output_dir, filename)
            try:
                output = open(path, 'xb')
                self.next_index += 1
                break
            except FileExistsError:
                self.next_index += 1
            except OSError as error:
                self.get_logger().error(
                    'Could not create PCD file %s: %s' % (path, error))
                return False

        try:
            with output:
                self.write_pcd(output, cloud, fields)
        except OSError as error:
            try:
                os.remove(path)
            except OSError as cleanup_error:
                self.get_logger().error(
                    'Could not remove incomplete PCD file %s: %s' %
                    (path, cleanup_error))
            self.get_logger().error(
                'Could not write PCD file %s: %s' % (path, error))
            return False

        self.get_logger().debug('Saved scan to %s' % path)
        return True

    @staticmethod
    def validate_cloud(cloud):
        if not cloud.fields:
            raise ValueError('point cloud has no fields')
        if cloud.point_step <= 0 or cloud.width <= 0 or cloud.height <= 0:
            raise ValueError('point cloud has an empty or invalid shape')
        if cloud.row_step < cloud.width * cloud.point_step:
            raise ValueError('row_step is smaller than the point data')
        if len(cloud.data) < cloud.row_step * cloud.height:
            raise ValueError('point cloud data is shorter than its dimensions')

        names = set()
        fields = []
        for field in cloud.fields:
            if field.name in names:
                raise ValueError('duplicate field name: %s' % field.name)
            names.add(field.name)
            field_type = FIELD_TYPES.get(field.datatype)
            if field_type is None or field.count < 1:
                raise ValueError(
                    'unsupported field: %s (datatype=%d, count=%d)' %
                    (field.name, field.datatype, field.count))
            size, type_name = field_type
            field_size = size * field.count
            if field.offset + field_size > cloud.point_step:
                raise ValueError(
                    'field %s exceeds point_step' % field.name)
            fields.append((field, size, type_name, field_size))

        missing_fields = REQUIRED_FMCW_FIELDS - names
        if missing_fields:
            raise ValueError(
                'missing FMCW per-point fields: %s' %
                ', '.join(sorted(missing_fields)))
        return fields

    @staticmethod
    def write_pcd(output, cloud, fields):
        point_count = cloud.width * cloud.height
        header = [
            '# .PCD v0.7 - Point Cloud Data file format',
            'VERSION 0.7',
            'FIELDS %s' % ' '.join(field.name for field, _, _, _ in fields),
            'SIZE %s' % ' '.join(str(size) for _, size, _, _ in fields),
            'TYPE %s' % ' '.join(
                type_name for _, _, type_name, _ in fields),
            'COUNT %s' % ' '.join(
                str(field.count) for field, _, _, _ in fields),
            'WIDTH %d' % cloud.width,
            'HEIGHT %d' % cloud.height,
            'VIEWPOINT 0 0 0 1 0 0 0',
            'POINTS %d' % point_count,
            'DATA binary',
        ]
        output.write(('\n'.join(header) + '\n').encode('ascii'))

        for row in range(cloud.height):
            for column in range(cloud.width):
                point_start = row * cloud.row_step + column * cloud.point_step
                for field, size, _, field_size in fields:
                    value = cloud.data[
                        point_start + field.offset:
                        point_start + field.offset + field_size]
                    if cloud.is_bigendian and size > 1:
                        value = b''.join(
                            value[i:i + size][::-1]
                            for i in range(0, field_size, size))
                    output.write(value)


def main(args=None):
    rclpy.init(args=args)
    node = SaveFmcwScansToPcd()
    try:
        if node.mcap_path:
            recorded_count = node.read_mcap()
            node.stop_saving()
            if node.saved_count != recorded_count:
                message = (
                    'Saved %d of %d recorded scans; %d scan(s) failed' %
                    (node.saved_count, recorded_count, node.failed_count))
                node.get_logger().error(message)
                raise RuntimeError(message)
            node.get_logger().info(
                'Saved all %d recorded scans to %s' %
                (recorded_count, node.output_dir))
        else:
            rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.stop_saving()
        node.destroy_node()
        if rclpy.ok():
            rclpy.shutdown()


if __name__ == '__main__':
    main()
