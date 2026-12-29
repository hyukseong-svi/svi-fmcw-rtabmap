#!/usr/bin/env python3
# FMCW UPDATES

# FMCW UPDATES
# Start Isaac Sim with an FMCW PointCloud2 publisher, then run:
#   ros2 launch rtabmap_demos isaac_sim_fmcw_icp.launch.py
#
# The point cloud should contain x, y, z, time, radial_velocity,
# co_polarization, and cross_polarization fields.

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument
from launch.conditions import IfCondition
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node


def generate_launch_description():
    use_sim_time = LaunchConfiguration('use_sim_time')
    cloud_topic = LaunchConfiguration('cloud_topic')
    frame_id = LaunchConfiguration('frame_id')
    odom_frame_id = LaunchConfiguration('odom_frame_id')
    odom_topic = LaunchConfiguration('odom_topic')
# FMCW UPDATES

    fmcw_icp_parameters = {
        'Icp/PointToPlane': 'false',
        'Icp/VoxelSize': '0.1',
        'Icp/MaxCorrespondenceDistance': '1.0',
# FMCW UPDATES
        'Icp/Iterations': '30',
        'Icp/FMCWVelocityWeight': '2.0',
        'Icp/FMCWVelocitySigma': '0.1',
        'Icp/FMCWPolarizationWeight': '0.25',
        'Icp/FMCWPolarizationSigma': '0.2',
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
            'publish_tf': False,
            'subscribe_scan_cloud': True,
            'approx_sync': False,
# FMCW UPDATES
            'Odom/Strategy': '0',
        }, fmcw_icp_parameters],
        remappings=[
            ('scan_cloud', cloud_topic),
            ('odom', odom_topic),
        ],
    )

    rtabmap = Node(
        package='rtabmap_slam',
        executable='rtabmap',
        name='rtabmap',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'frame_id': frame_id,
            'odom_frame_id': odom_frame_id,
            'subscribe_odom': True,
            'subscribe_scan_cloud': True,
            'subscribe_rgb': False,
            'subscribe_depth': False,
            'subscribe_scan': False,
            'approx_sync': False,
            'Reg/Strategy': '1',
            'Grid/Sensor': '0',
# FMCW UPDATES
            'Grid/3D': 'true',
            'Grid/FMCWVelocityThreshold': '0.1',
        }, fmcw_icp_parameters],
        remappings=[
            ('scan_cloud', cloud_topic),
            ('odom', odom_topic),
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
            'subscribe_odom_info': True,
            'subscribe_scan_cloud': True,
        }],
        remappings=[
            ('scan_cloud', cloud_topic),
            ('odom', odom_topic),
        ],
    )

    return LaunchDescription([
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
            description='Use the /clock published by Isaac Sim.',
        ),
        DeclareLaunchArgument(
# FMCW UPDATES
            'cloud_topic',
            default_value='/fmcw/points',
            description='Isaac Sim FMCW PointCloud2 topic.',
        ),
        DeclareLaunchArgument(
            'frame_id',
            default_value='fmcw_lidar',
            description='Frame of the incoming FMCW point cloud.',
        ),
        DeclareLaunchArgument(
            'odom_frame_id',
            default_value='odom',
            description='Frame used by ICP odometry and RTAB-Map.',
        ),
        DeclareLaunchArgument(
            'odom_topic',
            default_value='/icp_odometry/odom',
            description='ICP odometry topic consumed by RTAB-Map.',
        ),
        DeclareLaunchArgument(
            'rtabmap_viz',
            default_value='true',
            description='Launch the RTAB-Map visualizer.',
        ),
        icp_odometry,
        rtabmap,
        rtabmap_viz,
    ])
