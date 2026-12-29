# FMCW UPDATES
# rtabmap_bag_slam.launch.py

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, ExecuteProcess
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node


def generate_launch_description():
    bag = LaunchConfiguration('bag')
    use_sim_time = LaunchConfiguration('use_sim_time')

    return LaunchDescription([
        DeclareLaunchArgument(
            'bag',
            description='Path to the ROS 2 bag directory',
        ),
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
        ),

        # Play the bag clock and sensor data.
        ExecuteProcess(
            cmd=[
                'ros2', 'bag', 'play', bag,
                '--clock',
            ],
            output='screen',
        ),

        # Convert PointCloud2 into RTAB-Map's expected sensor data.
        Node(
            package='rtabmap_util',
            executable='point_cloud_to_depthimage',
            name='point_cloud_to_depthimage',
            output='screen',
            parameters=[{
                'use_sim_time': use_sim_time,
                'decimation': 1,
                'fill_holes_size': 0,
                ' K': [0.0] * 9,
            }],
            remappings=[
# FMCW UPDATES
                ('cloud', '/fmcw/points'),
                ('camera_info', '/fmcw/camera_info'),
                ('image', '/rtabmap/depth'),
            ],
        ),

        # RTAB-Map can use registered scans for lidar-only SLAM.
        Node(
            package='rtabmap_slam',
            executable='rtabmap',
            name='rtabmap',
            output='screen',
            parameters=[{
                'use_sim_time': use_sim_time,
                'frame_id': 'world',
                'odom_frame_id': 'world',
                'subscribe_scan_cloud': True,
                'approx_sync': True,
                'Mem/IncrementalMemory': 'true',
                'Mem/InitWMWithAllNodes': 'false',
                'Reg/Strategy': '1',
                'Grid/FromDepth': 'false',
                'Grid/3D': 'true',
                'Grid/RayTracing': 'true',
            }],
            remappings=[
# FMCW UPDATES
                ('scan_cloud', '/fmcw/points'),
                ('tf', '/tf'),
                ('tf_static', '/tf_static'),
            ],
        ),

        Node(
            package='rtabmap_viz',
            executable='rtabmap_viz',
            name='rtabmap_viz',
            output='screen',
            parameters=[{
                'use_sim_time': use_sim_time,
                'frame_id': 'world',
            }],
        ),

        Node(
            package='rviz2',
            executable='rviz2',
            name='rviz2',
            output='screen',
            parameters=[{'use_sim_time': use_sim_time}],
        ),
    ])

    