#!/usr/bin/env python3

import signal

import rclpy
from rclpy.duration import Duration
from rclpy.node import Node
from rclpy.time import Time
from tf2_ros import Buffer, TransformException, TransformListener
from visualization_msgs.msg import Marker


class SensorFrameMarker(Node):

    def __init__(self):
        super().__init__('sensor_frame_marker')
        self.sensor_frame = self.declare_parameter('sensor_frame', 'fmcw_lidar').value
        self.fixed_frame = self.declare_parameter('fixed_frame', 'map').value
        self.tf_buffer = Buffer()
        self.tf_listener = TransformListener(self.tf_buffer, self, spin_thread=True)
        self.publisher = self.create_publisher(Marker, '/sensor_frame_marker', 10)
        self.create_timer(0.1, self.publish_marker)

    def publish_marker(self):
        try:
            transform = self.tf_buffer.lookup_transform(
                self.fixed_frame, self.sensor_frame, Time())
        except TransformException as e:
            self.get_logger().warning(
                f'Waiting for transform {self.fixed_frame} -> {self.sensor_frame}: {e}',
                throttle_duration_sec=5.0)
            return

        marker = Marker()
        marker.header.frame_id = self.fixed_frame
        marker.header.stamp = self.get_clock().now().to_msg()
        marker.ns = 'sensor_frame'
        marker.id = 0
        marker.type = Marker.SPHERE
        marker.action = Marker.ADD
        marker.pose.position.x = transform.transform.translation.x
        marker.pose.position.y = transform.transform.translation.y
        marker.pose.position.z = transform.transform.translation.z
        marker.pose.orientation = transform.transform.rotation
        marker.scale.x = 0.15
        marker.scale.y = 0.15
        marker.scale.z = 0.15
        marker.color.r = 1.0
        marker.color.g = 1.0
        marker.color.b = 0.0
        marker.color.a = 1.0
        marker.lifetime = Duration(seconds=0.3).to_msg()
        self.publisher.publish(marker)


def main():
    rclpy.init()
    node = SensorFrameMarker()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        signal.signal(signal.SIGINT, signal.SIG_IGN)
        node.tf_listener.unregister()
        node.destroy_node()
        rclpy.try_shutdown()


if __name__ == '__main__':
    main()
