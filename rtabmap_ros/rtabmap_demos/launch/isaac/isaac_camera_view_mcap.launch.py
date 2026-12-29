#!/usr/bin/env python3
# FMCW UPDATES

import os

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, ExecuteProcess
from launch.conditions import IfCondition
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node


def generate_launch_description():
    mcap_path = LaunchConfiguration('mcap_path')
    storage_id = LaunchConfiguration('storage_id')
    play_bag = LaunchConfiguration('play_bag')
    bag_rate = LaunchConfiguration('bag_rate')
    rgb_topic = LaunchConfiguration('rgb_topic')
    depth_topic = LaunchConfiguration('depth_topic')

    return LaunchDescription([
        DeclareLaunchArgument(
            'mcap_path',
            default_value=os.path.expanduser(
                '~/Documents/heli_20261221_AllTopics_4Scans_0.mcap'
            ),
            description='Path to the MCAP containing the RGB and depth camera images.',
        ),
        DeclareLaunchArgument(
            'storage_id',
            default_value='mcap',
            description='ROS 2 bag storage plugin.',
        ),
        DeclareLaunchArgument(
            'play_bag',
            default_value='true',
            description='Play the camera image topics from the bag.',
        ),
        DeclareLaunchArgument(
            'bag_rate',
            default_value='1.0',
            description='MCAP playback rate.',
        ),
        DeclareLaunchArgument(
            'rgb_topic',
            default_value='/drone1/camera/color/image_raw',
            description='RGB camera image topic.',
        ),
        DeclareLaunchArgument(
            'depth_topic',
            default_value='/drone1/camera/depth',
            description='Depth camera image topic.',
        ),
        Node(
            package='rqt_image_view',
            executable='rqt_image_view',
            name='rgb_image_view',
            arguments=[rgb_topic],
            output='screen',
        ),
        Node(
            package='rqt_image_view',
            executable='rqt_image_view',
            name='depth_image_view',
            arguments=[depth_topic],
            output='screen',
        ),
        ExecuteProcess(
            condition=IfCondition(play_bag),
            cmd=[
                'ros2', 'bag', 'play', mcap_path,
                '--storage', storage_id,
                '--clock',
                '--rate', bag_rate,
                '--topics', rgb_topic, depth_topic,
            ],
            output='screen',
        ),
    ])
