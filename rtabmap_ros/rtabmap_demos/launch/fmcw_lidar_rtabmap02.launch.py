# FMCW UPDATES
from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node


def generate_launch_description():
    #use_sim_time = LaunchConfiguration('use_sim_time')
    use_sim_time = True 

# FMCW UPDATES
    #lidar_topic = '/fmcw/points'

    rtabmap_params = {
        'use_sim_time': use_sim_time,
        'frame_id': 'fmcw_lidar',
        'odom_frame_id': 'fmcw_lidar',  # Use /tf directly for odometry
        'fixed_frame': 'world', 
        'sensor_frame': 'fmcw_lidar', 
        #'map_frame_id': 'map',
        'subscribe_depth': False,
        'subscribe_rgb': False,
        'subscribe_scan_cloud': True,
        'approx_sync': True,
        # RTAB-Map 3D LiDAR SLAM tuning parameters
        'Reg/Strategy': '1',  # 1 = ICP (Point Cloud registration)
        'Icp/VoxelSize': '0.1',  # Downsample resolution (meters)
        'Icp/MaxCorrespondenceDistance': '1.0',
        'Icp/PointToPlane': 'true',
        'Icp/Iterations': '30',
        'RGBD/NeighborLinkRefining': 'true',  # Refine odometry with ICP
        'RGBD/ProximityBySpace': 'true',  # Enable loop closure via 3D proximity
        'Grid/Sensor': '0',  # 0 = Create occupancy grid from laser scan
        'Grid/3D': 'true',  # Generate 3D OctoMap/PointCloud map
    }

    remappings = [
# FMCW UPDATES
        ('scan_cloud', '/fmcw/points'),
        ('imu', '/drone1/sensors/imu')]

    return LaunchDescription([
        DeclareLaunchArgument('use_sim_time', default_value='true', description='Use simulation (ROS bag) clock'),

        # 1. RTAB-Map SLAM Node
        Node(
            package='rtabmap_slam',
            executable='rtabmap',
            name='rtabmap',
            output='screen',
            arguments=['-d'],  # Delete previous database on start
            parameters=[rtabmap_params],
            remappings=[
# FMCW UPDATES
                #('scan_cloud', '/fmcw/points/deskewed'),
                ('imu', '/imu'),
            ],
        ),

        # 2. RTAB-Map visualizer for 3D point cloud and graph inspection
        Node(
            package='rtabmap_viz',
            executable='rtabmap_viz',
            name='rtabmap_viz',
            output='screen',
            parameters=[rtabmap_params],
            #remappings=[
# FMCW UPDATES
            #    ('scan_cloud', '/fmcw/points/deskewed'),
            #],
        ),

        # 3. RViz2 Visualization
        Node(
            package='rviz2',
            executable='rviz2',
            name='rviz2',
            output='screen',
            parameters=[{'use_sim_time': use_sim_time}],
            #remappings=[
# FMCW UPDATES
            #    ('scan_cloud', '/fmcw/points/deskewed'),
            #],
        ),
    ])

