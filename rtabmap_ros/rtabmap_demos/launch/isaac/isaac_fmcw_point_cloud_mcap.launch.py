#!/usr/bin/env python3
# FMCW UPDATES

import os

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, ExecuteProcess
from launch.conditions import IfCondition
from launch.substitutions import LaunchConfiguration, PathJoinSubstitution
from launch_ros.actions import Node
from launch_ros.substitutions import FindPackageShare


def generate_launch_description():
    mcap_path = LaunchConfiguration('mcap_path')
    storage_id = LaunchConfiguration('storage_id')
    play_bag = LaunchConfiguration('play_bag')
    bag_rate = LaunchConfiguration('bag_rate')
    start_offset = LaunchConfiguration('start_offset')
    lidar_topic = LaunchConfiguration('lidar_topic')

    rviz_config = PathJoinSubstitution([
        FindPackageShare('rtabmap_demos'),
        'config',
# FMCW UPDATES
        'isaac_fmcw_point_cloud.rviz',
    ])

    return LaunchDescription([
        DeclareLaunchArgument(
            'mcap_path',
            default_value=os.path.expanduser(
                '~/Documents/heli_20261221_AllTopics_4Scans_0.mcap'
            ),
# FMCW UPDATES
            description='Path to the MCAP containing FMCW point clouds.',
        ),
        DeclareLaunchArgument(
            'storage_id',
            default_value='mcap',
            description='ROS 2 bag storage plugin.',
        ),
        DeclareLaunchArgument(
            'play_bag',
            default_value='true',
            description='Play the point cloud topic from the bag.',
        ),
        DeclareLaunchArgument(
            'bag_rate',
            default_value='1.0',
            description='MCAP playback rate.',
        ),
        DeclareLaunchArgument(
            'start_offset',
            default_value='23.5',
# FMCW UPDATES
            description='Start before the first FMCW point cloud at approximately 24.05 seconds.',
        ),
        DeclareLaunchArgument(
            'lidar_topic',
            default_value='/fmcw/points',
            description='FMCW PointCloud2 topic.',
        ),
        Node(
            package='rviz2',
            executable='rviz2',
            name='point_cloud_viewer',
            arguments=['-d', rviz_config],
            output='screen',
        ),
        ExecuteProcess(
            condition=IfCondition(play_bag),
            cmd=[
                'ros2', 'bag', 'play', mcap_path,
                '--storage', storage_id,
                '--start-offset', start_offset,
                '--rate', bag_rate,
                '--topics', lidar_topic,
            ],
            output='screen',
        ),
    ])
