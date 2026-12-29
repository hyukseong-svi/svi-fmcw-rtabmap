# FMCW UPDATES
# Generated for Apache_test_slow_orbit.mcap ROSbag info
# 
# Hyukseong Kwon (Dec 4, 2026)

import os
from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node


def generate_launch_description():
    # Launch configurations
    use_sim_time = LaunchConfiguration('use_sim_time')
    frame_id = LaunchConfiguration('frame_id')
    odom_frame_id = LaunchConfiguration('odom_frame_id')
    rgb_topic = LaunchConfiguration('rgb_topic')
    depth_topic = LaunchConfiguration('depth_topic')
    camera_info_topic = LaunchConfiguration('camera_info_topic')
    scan_cloud_topic = LaunchConfiguration('scan_cloud_topic')
    imu_topic = LaunchConfiguration('imu_topic')

    # Declare launch arguments (set use_sim_time to true for rosbag playback)
    declare_use_sim_time = DeclareLaunchArgument(
        'use_sim_time',
        default_value='true',
        description='Use simulation (rosbag) clock if true',
    )

    declare_frame_id = DeclareLaunchArgument(
        'frame_id',
        default_value='base_link',
        description='Base frame of the drone (check your /tf tree)',
    )

    declare_odom_frame_id = DeclareLaunchArgument(
        'odom_frame_id',
        default_value='odom',
        description='Odometry frame from TF (leave empty if using odom_topic)',
    )

    # Verify exact RGB topic name (truncated in provided bag info)
    declare_rgb_topic = DeclareLaunchArgument(
        'rgb_topic',
        default_value='/drone1/camera/color/image_raw',
        description='RGB image topic',
    )

    declare_depth_topic = DeclareLaunchArgument(
        'depth_topic',
        default_value='/drone1/camera/depth',
        description='Depth image topic',
    )

    declare_camera_info_topic = DeclareLaunchArgument(
        'camera_info_topic',
        default_value='/drone1/camera/color/camera_info',
        description='Camera info topic',
    )

    declare_scan_cloud_topic = DeclareLaunchArgument(
        'scan_cloud_topic',
        default_value='/drone1/lidar/pointcloud',
        description='3D LiDAR PointCloud2 topic',
    )

    declare_imu_topic = DeclareLaunchArgument(
        'imu_topic',
        default_value='/drone1/sensors/imu',
        description='IMU topic',
    )

    # RTAB-Map SLAM Node
    rtabmap_slam_node = Node(
        package='rtabmap_slam',
        executable='rtabmap',
        name='rtabmap',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'frame_id': frame_id,
            'odom_frame_id': odom_frame_id,
            'map_frame_id': 'map',
            # Subscriptions
            'subscribe_depth': True,
            'subscribe_rgb': True,
            'subscribe_scan_cloud': True,
            'subscribe_odom_info': False,
            # Synchronization (vital when mixing 10Hz LiDAR, 30Hz Camera, and 250Hz TF)
            'approx_sync': True,
            'approx_sync_max_interval': 0.05,
            'topic_queue_size': 30,
            'sync_queue_size': 30,
            # TF tolerance for high-rate drone state estimation
            'wait_for_transform': 0.2,
            # RTAB-Map Core Parameters (strings required for RTAB-Map internal params)
            'RGBD/NeighborLinkRefining': (
                'true'
            ),  # Refine odometry with LiDAR ICP
            'RGBD/ProximityBySpace': 'true',  # Local loop closure using LiDAR
            'RGBD/AngularUpdate': '0.05',  # Update map every ~3 deg
            'RGBD/LinearUpdate': '0.10',  # Update map every 10 cm
            'Reg/Strategy': '1',  # 0=Vis, 1=ICP (LiDAR), 2=Vis+ICP
            'Reg/Force3DoF': 'false',  # False = Full 6DoF SLAM for drones!
            'Icp/VoxelSize': '0.1',  # Downsample LiDAR cloud for faster ICP
            'Icp/MaxCorrespondenceDistance': '0.5',
            'Grid/Sensor': '2',  # 0=Depth, 1=LiDAR, 2=Both
            'Grid/3D': 'true',  # Generate 3D OctoMap/PointCloud
        }],
        remappings=[
            ('rgb/image', rgb_topic),
            ('depth/image', depth_topic),
            ('rgb/camera_info', camera_info_topic),
            ('scan_cloud', scan_cloud_topic),
            ('imu', imu_topic),
        ],
        arguments=['-d'],  # Delete previous database on start (~/.ros/rtabmap.db)
    )

    # RTAB-Map Visualization Node (Optional - comment out if running headless)
    rtabmap_viz_node = Node(
        package='rtabmap_viz',
        executable='rtabmap_viz',
        name='rtabmap_viz',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'frame_id': frame_id,
            'odom_frame_id': odom_frame_id,
            'subscribe_depth': True,
            'subscribe_rgb': True,
            'subscribe_scan_cloud': True,
            'approx_sync': True,
            'topic_queue_size': 30,
            'sync_queue_size': 30,
        }],
        remappings=[
            ('rgb/image', rgb_topic),
            ('depth/image', depth_topic),
            ('rgb/camera_info', camera_info_topic),
            ('scan_cloud', scan_cloud_topic),
            ('imu', imu_topic),
        ],
    )

    return LaunchDescription([
        declare_use_sim_time,
        declare_frame_id,
        declare_odom_frame_id,
        declare_rgb_topic,
        declare_depth_topic,
        declare_camera_info_topic,
        declare_scan_cloud_topic,
        declare_imu_topic,
        rtabmap_slam_node,
        rtabmap_viz_node,
    ])

