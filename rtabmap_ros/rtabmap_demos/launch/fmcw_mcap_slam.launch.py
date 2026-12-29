#!/usr/bin/env python3
# FMCW UPDATES

import os

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, ExecuteProcess
from launch.conditions import IfCondition
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node


# This bag's metadata fields are not yet mapped by the ROS ICP converter, so this launch
# FMCW UPDATES
# uses the cloud geometry only and leaves per-point deskewing and FMCW weights disabled.
def generate_launch_description():
    mcap_path = LaunchConfiguration('mcap_path')
    play_bag = LaunchConfiguration('play_bag')
    bag_rate = LaunchConfiguration('bag_rate')
    use_sim_time = LaunchConfiguration('use_sim_time')
    cloud_topic = LaunchConfiguration('cloud_topic')
    frame_id = LaunchConfiguration('frame_id')
    odom_frame_id = LaunchConfiguration('odom_frame_id')
    database_path = LaunchConfiguration('database_path')

    rtabmap_parameters = {
        'use_sim_time': use_sim_time,
        'frame_id': frame_id,
        'odom_frame_id': odom_frame_id,
        'map_frame_id': 'map',
        'database_path': database_path,
        'subscribe_odom': True,
        'subscribe_scan_cloud': True,
        'subscribe_rgb': False,
        'subscribe_depth': False,
        'subscribe_scan': False,
        'approx_sync': False,
        'wait_for_transform': 0.2,
        'Reg/Strategy': '1',
        'Icp/PointToPlane': 'false',
        'Icp/VoxelSize': '0.1',
        'Icp/MaxCorrespondenceDistance': '1.0',
        'RGBD/NeighborLinkRefining': 'true',
        'RGBD/ProximityBySpace': 'true',
        'Grid/Sensor': '0',
        'Grid/3D': 'true',
    }

    icp_odometry = Node(
        package='rtabmap_odom',
        executable='icp_odometry',
        name='icp_odometry',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'frame_id': frame_id,
            'odom_frame_id': odom_frame_id,
# FMCW UPDATES
            # The bag already publishes world -> fmcw_lidar for sensor motion.
            'publish_tf': False,
            'subscribe_scan_cloud': True,
            'subscribe_imu': False,
            'approx_sync': False,
            'wait_for_transform': 0.2,
            'scan_voxel_size': 0.1,
            'Icp/PointToPlane': 'false',
            'Icp/VoxelSize': '0.1',
            'Icp/MaxCorrespondenceDistance': '1.0',
            'Icp/Iterations': '30',
            'Odom/Strategy': '0',
        }],
        remappings=[
            ('scan_cloud', cloud_topic),
            ('odom', '/icp_odometry/odom'),
        ],
    )

    rtabmap = Node(
        package='rtabmap_slam',
        executable='rtabmap',
        name='rtabmap',
        output='screen',
        arguments=['--delete_db_on_start'],
        parameters=[rtabmap_parameters],
        remappings=[
            ('scan_cloud', cloud_topic),
            ('odom', '/icp_odometry/odom'),
        ],
    )

    rtabmap_viz = Node(
        condition=IfCondition(LaunchConfiguration('rtabmap_viz')),
        package='rtabmap_viz',
        executable='rtabmap_viz',
        name='rtabmap_viz',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'frame_id': frame_id,
            'odom_frame_id': odom_frame_id,
            'subscribe_scan_cloud': True,
            'subscribe_odom': True,
            'approx_sync': False,
        }],
        remappings=[
            ('scan_cloud', cloud_topic),
            ('odom', '/icp_odometry/odom'),
        ],
    )

    play_mcap = ExecuteProcess(
        condition=IfCondition(play_bag),
        cmd=[
            'ros2', 'bag', 'play', mcap_path,
            '--storage', 'mcap',
            '--clock',
            '--rate', bag_rate,
        ],
        output='screen',
    )

    return LaunchDescription([
        DeclareLaunchArgument(
            'mcap_path',
            default_value=os.path.expanduser(
                '~/Documents/heli_live_bag_02.mcap'
            ),
# FMCW UPDATES
            description='Path to the FMCW ROS 2 MCAP bag.',
        ),
        DeclareLaunchArgument(
            'play_bag',
            default_value='true',
            description='Play the MCAP automatically with simulated time.',
        ),
        DeclareLaunchArgument(
            'bag_rate',
            default_value='1.0',
            description='MCAP playback rate.',
        ),
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
            description='Use the /clock published during MCAP playback.',
        ),
        DeclareLaunchArgument(
            'cloud_topic',
# FMCW UPDATES
            default_value='/fmcw/points',
            description='FMCW PointCloud2 topic recorded in the bag.',
        ),
        DeclareLaunchArgument(
            'frame_id',
            default_value='fmcw_lidar',
            description='Frame of the point cloud recorded in the bag.',
        ),
        DeclareLaunchArgument(
            'odom_frame_id',
            default_value='odom',
            description='Frame used by ICP odometry and RTAB-Map.',
        ),
        DeclareLaunchArgument(
            'database_path',
# FMCW UPDATES
            default_value=os.path.expanduser('~/.ros/heli_live_fmcw.db'),
            description='RTAB-Map database path; the database is reset at launch.',
        ),
        DeclareLaunchArgument(
            'rtabmap_viz',
            default_value='true',
            description='Launch the RTAB-Map visualizer.',
        ),
        icp_odometry,
        rtabmap,
        rtabmap_viz,
        play_mcap,
    ])
