# FMCW UPDATES
import os
from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, ExecuteProcess
from launch.conditions import IfCondition
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node


def generate_launch_description():
    # Launch Configurations
    use_sim_time = LaunchConfiguration('use_sim_time')
    mcap_path = LaunchConfiguration('mcap_path')
    play_bag = LaunchConfiguration('play_bag')
    frame_id = LaunchConfiguration('frame_id')
    
    # Sensor Topics (Update these to match your Isaac Sim OmniGraph publishers)
    rgb_topic = LaunchConfiguration('rgb_topic')
    depth_topic = LaunchConfiguration('depth_topic')
    camera_info_topic = LaunchConfiguration('camera_info_topic')
    lidar_topic = LaunchConfiguration('lidar_topic')
    imu_topic = LaunchConfiguration('imu_topic')

    declare_args = [
        DeclareLaunchArgument('use_sim_time', default_value='true', description='Use simulation clock from MCAP'),
        DeclareLaunchArgument('mcap_path', default_value='/path/to/your/isaac_drone_dataset.mcap', description='Path to MCAP file'),
        DeclareLaunchArgument('play_bag', default_value='true', description='Automatically play the MCAP bag'),
        DeclareLaunchArgument('frame_id', default_value='base_link', description='Drone root/base frame ID'),
        
        DeclareLaunchArgument('rgb_topic', default_value='/drone/camera/rgb/image_raw'),
        DeclareLaunchArgument('depth_topic', default_value='/drone/camera/depth/image_raw'),
        DeclareLaunchArgument('camera_info_topic', default_value='/drone/camera/rgb/camera_info'),
        DeclareLaunchArgument('lidar_topic', default_value='/drone/lidar/points'),
        DeclareLaunchArgument('imu_topic', default_value='/drone/imu/data'),
    ]

    # Common parameters for 6DoF Drone SLAM
    shared_parameters = {
        'use_sim_time': use_sim_time,
        'frame_id': frame_id,
        'odom_frame_id': 'odom',
        'map_frame_id': 'map',
        'wait_imu_to_init': True,
        'approx_sync': True,
        'queue_size': 30,
        # 6DoF Drone Mode (Do NOT force 3DoF planar motion)
        'Reg/Force3DoF': 'false',
        'Optimizer/GravitySigma': '0.3',  # Use IMU gravity vector to constrain roll/pitch drift
    }

    # 1. RGB-D Synchronization Node
    # Bundles RGB, Depth, and CameraInfo into a single rgbd_image topic for cleaner sync with LiDAR
    rgbd_sync_node = Node(
        package='rtabmap_sync',
        executable='rgbd_sync',
        name='rgbd_sync',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'approx_sync': True,
            'approx_sync_max_interval': 0.02,
        }],
        remappings=[
            ('rgb/image', rgb_topic),
            ('depth/image', depth_topic),
            ('rgb/camera_info', camera_info_topic),
            ('rgbd_image', '/drone/rgbd_image'),
        ]
    )

    # 2. 3D LiDAR + IMU Odometry Node (ICP Odometry)
    # Computes 6DoF odometry from 3D point clouds deskewed/assisted by the IMU
    icp_odometry_node = Node(
        package='rtabmap_odom',
        executable='icp_odometry',
        name='icp_odometry',
        output='screen',
        parameters=[shared_parameters, {
            'subscribe_scan_cloud': True,
            'subscribe_imu': True,
            'deskewing': True,               # Deskew LiDAR points during fast drone maneuvers
            'Icp/PointToPlane': 'true',
            'Icp/VoxelSize': '0.2',          # Adjust based on indoor (0.1) vs outdoor (0.3-0.5) scale
            'Icp/MaxCorrespondenceDistance': '1.0',
            'Odom/Strategy': '0',            # Frame-to-Map ICP
            'OdomF2M/ScanSubtractRadius': '0.2',
            'OdomF2M/ScanMaxSize': '15000',
        }],
        remappings=[
            ('scan_cloud', lidar_topic),
            ('imu', imu_topic),
            ('odom', '/drone/odom'),
        ]
    )

    # 3. Core RTAB-Map SLAM Node
    # Fuses LiDAR geometry, RGB-D visual loop closures, and IMU orientation
    rtabmap_slam_node = Node(
        package='rtabmap_slam',
        executable='rtabmap',
        name='rtabmap',
        output='screen',
        arguments=['--delete_db_on_start'],  # Starts a fresh map each run
        parameters=[shared_parameters, {
            'subscribe_depth': False,
            'subscribe_rgbd': True,
            'subscribe_scan_cloud': True,
            'subscribe_imu': True,
            'Reg/Strategy': '2',             # 0=Vis, 1=ICP, 2=Vis+ICP (Fuses Camera + LiDAR for loop closure)
            'Vis/FeatureType': '6',          # GFTT/BRIEF
            'RGBD/NeighborLinkRefining': 'true',
            'RGBD/ProximityBySpace': 'true',
            'RGBD/AngularUpdate': '0.05',    # Update map more frequently for agile drone flight
            'RGBD/LinearUpdate': '0.1',
            'Grid/Sensor': '0',              # 0=Laser scan (LiDAR), 1=Depth image, 2=Both
            'Grid/3D': 'true',               # Generate 3D OctoMap/PointCloud for aerial navigation
            'Grid/RayTracing': 'true',       # Clear free space in 3D voxels
        }],
        remappings=[
            ('rgbd_image', '/drone/rgbd_image'),
            ('scan_cloud', lidar_topic),
            ('imu', imu_topic),
            ('odom', '/drone/odom'),
        ]
    )

    # 4. Visualization Node (RTAB-Map GUI)
    rtabmap_viz_node = Node(
        package='rtabmap_viz',
        executable='rtabmap_viz',
        name='rtabmap_viz',
        output='screen',
        parameters=[shared_parameters, {
            'subscribe_rgbd': True,
            'subscribe_scan_cloud': True,
            'subscribe_odom_info': True,
        }],
        remappings=[
            ('rgbd_image', '/drone/rgbd_image'),
            ('scan_cloud', lidar_topic),
            ('odom', '/drone/odom'),
        ]
    )

    # 5. MCAP Bag Playback with Simulated Clock
    mcap_play_cmd = ExecuteProcess(
        condition=IfCondition(play_bag),
        cmd=['ros2', 'bag', 'play', mcap_path, '--storage', 'mcap', '--clock', '--rate', '1.0'],
        output='screen'
    )

    return LaunchDescription(
        declare_args + [
            rgbd_sync_node,
            icp_odometry_node,
            rtabmap_slam_node,
            rtabmap_viz_node,
            mcap_play_cmd,
        ]
    )

    