# FMCW UPDATES
# RTAB-Map test launch code with Carson's Isaac-sim-generated ROS bag
# Hyukseong Kwon (Dec 7, 2026) 

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node

def generate_launch_description():
    use_sim_time = LaunchConfiguration('use_sim_time', default='true')

    # Common parameters for RTAB-Map nodes
    rtabmap_parameters = [{
        'frame_id': 'drone_base_link',
        'odom_frame_id': 'drone_base_link',
        #'odom_frame_id': 'map',          # Using the ROS bag's TF frame as odometry reference
        #'map_frame_id': 'map',
        'subscribe_depth': False,
        'subscribe_rgb': True,
        'subscribe_scan_cloud': True,
        'subscribe_odom_info': False,
        'approx_sync': True,
        'wait_imu_to_init': True,
        'use_sim_time': use_sim_time,
        
        # RTAB-Map SLAM / Mapping parameters
        'RGBD/NeighborLinkRefining': 'true',
        'RGBD/ProximityBySpace': 'true',
        'RGBD/AngularUpdate': '0.05',
        'RGBD/LinearUpdate': '0.05',
        'RGBD/OptimizeFromGraphEnd': 'false',
        'Reg/Strategy': '1',             # 1 = ICP (LiDAR)
        'Reg/Force3DoF': 'false',        # Full 6DoF for UAV
        'Icp/VoxelSize': '0.1',
        'Icp/MaxCorrespondenceDistance': '0.5',
    }]

    remappings = [
        ('rgb/image', '/drone1/camera/color/image_raw'),
        ('rgb/camera_info', '/drone1/camera/color/camera_info'),
        ('scan_cloud', '/drone1/lidar/pointcloud_deskewed'), # Subscribes to deskewed output
        ('imu', '/drone1/sensors/imu'),
    ]

    return LaunchDescription([
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
            description='Use simulation (ROS bag) clock if true'
        ),

        # 1. RTAB-Map SLAM Node
        Node(
            package='rtabmap_slam',
            executable='rtabmap',
            name='rtabmap',
            output='screen',
            parameters=rtabmap_parameters,
            remappings=remappings,
            arguments=['-d']  # Deletes previous database on startup (~/.ros/rtabmap.db)
        ),

        # 2. RTAB-Map Visualization (or RViz2)
        Node(
            package='rtabmap_viz',
            executable='rtabmap_viz',
            name='rtabmap_viz',
            output='screen',
            parameters=rtabmap_parameters,
            remappings=remappings
        ),

        # 3. Launch standard RViz2 instead of/alongside rtabmap_viz
        Node(
            package='rviz2',
            executable='rviz2',
            name='rviz2',
            output='screen',
            parameters=[{'use_sim_time': use_sim_time}]
        )
    ])

    