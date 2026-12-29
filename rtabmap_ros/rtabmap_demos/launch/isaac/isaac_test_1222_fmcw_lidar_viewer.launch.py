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
    rviz_config = LaunchConfiguration('rviz_config')

    default_rviz_config = PathJoinSubstitution([
        FindPackageShare('rtabmap_demos'),
        'config',
# FMCW UPDATES
        'isaac_test_1222_fmcw_lidar.rviz',
    ])

    return LaunchDescription([
        DeclareLaunchArgument(
            'mcap_path',
            default_value=os.path.expanduser(
# FMCW UPDATES
                '~/Documents/Test_1222_FMCW_Continuous_0.mcap'
            ),
            description='Path to the FMCW LiDAR MCAP recording.',
        ),
        DeclareLaunchArgument(
            'storage_id',
            default_value='mcap',
            description='ROS 2 bag storage plugin.',
        ),
        DeclareLaunchArgument(
            'play_bag',
            default_value='true',
# FMCW UPDATES
            description='Play the FMCW point cloud topic from the bag.',
        ),
        DeclareLaunchArgument(
            'bag_rate',
            default_value='5.0',
            description='MCAP playback rate.',
        ),
        DeclareLaunchArgument(
            'start_offset',
            default_value='130.0',
            description=(
# FMCW UPDATES
                'Start before the first FMCW cloud, recorded at about 137.39 s.'
            ),
        ),
        DeclareLaunchArgument(
            'lidar_topic',
# FMCW UPDATES
            default_value='/fmcw/points',
            description='FMCW PointCloud2 topic to display.',
        ),
        DeclareLaunchArgument(
            'rviz_config',
            default_value=default_rviz_config,
# FMCW UPDATES
            description='RViz configuration for the FMCW LiDAR cloud.',
        ),
        Node(
            package='rviz2',
            executable='rviz2',
# FMCW UPDATES
            name='fmcw_lidar_viewer',
            arguments=['-d', rviz_config],
            remappings=[('/fmcw/points', lidar_topic)],
            output='screen',
        ),
        ExecuteProcess(
            condition=IfCondition(play_bag),
            cmd=[
                'ros2', 'bag', 'play', mcap_path,
                '--storage', storage_id,
                '--start-offset', start_offset,
                '--rate', bag_rate,
                '--disable-keyboard-controls',
                '--topics', lidar_topic,
            ],
            output='screen',
        ),
    ])
