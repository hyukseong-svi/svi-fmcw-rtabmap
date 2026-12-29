# FMCW UPDATES
# RTAB-Map test launch code with Carson's Isaac-sim-generated ROS bag
# Hyukseong Kwon (Dec 7, 2026) 

from launch import LaunchDescription
from launch.actions import (
    DeclareLaunchArgument,
    EmitEvent,
    ExecuteProcess,
    RegisterEventHandler,
)
from launch.substitutions import LaunchConfiguration
from launch.conditions import IfCondition
from launch.event_handlers import OnProcessExit
from launch.events import Shutdown
from launch_ros.actions import Node

import os
from ament_index_python.packages import get_package_share_directory

def generate_launch_description():
    localization = LaunchConfiguration('localization')
    use_sim_time = LaunchConfiguration('use_sim_time')
    mcap_path = LaunchConfiguration('mcap_path')
    play_bag = LaunchConfiguration('play_bag')
    idle_timeout = LaunchConfiguration('sensor_idle_timeout')
    final_cloud_topic = LaunchConfiguration('final_cloud_topic')
    final_cloud_path = LaunchConfiguration('final_cloud_path')

    # Common parameters for RTAB-Map
    parameters = {
        'frame_id': 'drone_base_link',  
        'odom_frame_id': 'map',
        'map_frame_id': 'rtabmap_map',
        'use_sim_time': use_sim_time,
        
        # Sensor subscriptions
        'subscribe_depth': True,
        'subscribe_rgb': True,
        'subscribe_scan_cloud': True,
        'subscribe_odom_info': False,
        
        # Synchronization (Crucial for Isaac Sim bags where camera/lidar rates differ)
        'approx_sync': True,
        'approx_sync_max_interval': 0.05,
        'topic_queue_size': 30,
        'sync_queue_size': 30,
        'qos_image': 2,        # 2 = Best Effort (Common in Isaac Sim), change to 1 if Reliable
        'qos_camera_info': 2,
        'qos_scan': 2,
        'qos_imu': 2,

        # RTAB-Map SLAM Tuning for RGB-D + 3D LiDAR. Grid/Sensor=2 includes
        # RGB-colored depth points alongside the LiDAR points in the final map.
        'Reg/Strategy': '1',             # 0=Vis, 1=ICP, 2=Vis+ICP (1 works great with 3D LiDAR)
        'Reg/Force3DoF': 'false',        # False for 6DoF drone movement
        'RGBD/NeighborLinkRefining': 'true',
        'RGBD/ProximityBySpace': 'true',
        'RGBD/AngularUpdate': '0.05',
        'RGBD/LinearUpdate': '0.05',
        'Mem/NotLinkedNodesKept': 'false',
        'Mem/IncrementalMemory': 'true',
        
        # ICP parameters for 3D LiDAR pointcloud
        'Icp/VoxelSize': '0.1',
        'Icp/MaxCorrespondenceDistance': '0.5',
        'Grid/Sensor': '2',
        'Grid/3D': 'true',
        'Grid/RayTracing': 'true',
    }

    # Topic remappings matching your MCAP info
    remappings = [
        ('rgb/image', '/drone1/camera/color/image_raw'),
        ('rgb/camera_info', '/drone1/camera/color/camera_info'),
        ('depth/image', '/drone1/camera/depth'),
        ('scan_cloud', '/drone1/lidar/pointcloud'),
        ('imu', '/drone1/sensors/imu')]

    # RViz config 
    config_rviz = os.path.join(
        get_package_share_directory('rtabmap_demos'), 'config', 'isaac_sim_drone_demo_mcap3.rviz'
    )

    # Returning nodes 
    save_point_cloud = Node(
        package='rtabmap_demos',
        executable='save_point_cloud_when_idle.py',
        name='save_point_cloud_when_idle',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'idle_timeout': idle_timeout,
            'cloud_topic': final_cloud_topic,
            'rgb_topic': '/drone1/camera/color/image_raw',
            'depth_topic': '/drone1/camera/depth',
            'camera_info_topic': '/drone1/camera/color/camera_info',
            'lidar_topic': '/drone1/lidar/pointcloud',
            'imu_topic': '/drone1/sensors/imu',
            'output_path': final_cloud_path,
        }],
    )

    return LaunchDescription([
        DeclareLaunchArgument('use_sim_time', default_value='true', description='Use simulation (MCAP bag) clock if true'),
        #DeclareLaunchArgument('mcap_path', default_value=os.path.expanduser('~/Documents/apache_test_2_fast.mcap'), description='Path to the MCAP bag'),
        DeclareLaunchArgument('mcap_path', default_value=os.path.expanduser('~/Documents/rosbag2_2026_12_27-21_04_55_0.mcap'), description='Path to the MCAP bag'),
        DeclareLaunchArgument('play_bag', default_value='true', description='Automatically play the MCAP bag'),
        DeclareLaunchArgument('rtabmap_viz',  default_value='true',  description='Launch RTAB-Map UI (optional).'),
        DeclareLaunchArgument('rviz',         default_value='true', description='Launch RVIZ (optional).'),
        DeclareLaunchArgument('localization', default_value='false', description='Launch in localization mode.'),
        DeclareLaunchArgument('rviz_cfg', default_value=config_rviz,  description='Configuration path of rviz2.'),
        DeclareLaunchArgument(
            'sensor_idle_timeout',
            default_value='10.0',
            description='Save the final cloud after no sensor data is received for this many seconds.',
        ),
        DeclareLaunchArgument(
            'final_cloud_topic',
            default_value='/final_cloud_map',
            description='Latched assembled point cloud topic to save.',
        ),
        DeclareLaunchArgument(
            'final_cloud_path',
            default_value=os.path.expanduser(
                '~/Documents/isaac_sim_final_point_cloud.pcd'
            ),
            description='PCD file written after sensor input becomes idle.',
        ),

        # Nodes to launch
        Node(
            package='rtabmap_sync', 
            executable='rgbd_sync', 
            output='screen',
            parameters=[parameters,
              {'image_transport':'raw',
               'depth_transport':'raw',
               'approx_sync_max_interval': 0.02}],
            remappings=remappings),

        # Core RTAB-Map SLAM Node
        Node(
            package='rtabmap_slam',
            executable='rtabmap',
            output='screen',
            parameters=[parameters],
            remappings=remappings,
            arguments=['-d']  # '-d' deletes the previous database (~/.ros/rtabmap.db) on start
        ),

        # Assemble camera-colored RGB-D points and LiDAR geometry into the final cloud.
        Node(
            package='rtabmap_util',
            executable='map_assembler',
            output='screen',
            parameters=[{
                'use_sim_time': use_sim_time,
                'rtabmap': 'rtabmap',
                'initialize_from_rtabmap_timeout': 0.0,
                'latch': True,
                'Grid/Sensor': '2',
                'Grid/3D': 'true',
                'Grid/RayTracing': 'true',
            }],
            remappings=[
                ('mapData', '/mapData'),
                ('cloud_map', '/final_cloud_map'),
            ],
        ),

        # Save the final assembled cloud when all sensor streams have been idle
        # for 10 seconds.
        save_point_cloud,
        RegisterEventHandler(
            OnProcessExit(
                target_action=save_point_cloud,
                on_exit=[
                    EmitEvent(
                        event=Shutdown(
                            reason='Sensor streams idle; final point cloud saved'
                        )
                    )
                ],
            )
        ),

        # RTAB-Map SLAM for localization 
        Node(
            condition=IfCondition(localization),
            package='rtabmap_slam', 
            executable='rtabmap', 
            output='screen',
            parameters=[parameters,
              {'Mem/IncrementalMemory':'False',
               'Mem/InitWMWithAllNodes':'True'}],
            remappings=remappings),

        # RTAB-Map Visualization Node
        Node(
            package='rtabmap_viz',
            executable='rtabmap_viz',
            output='screen',
            parameters=[parameters],
            remappings=remappings
        ),

        # RViz visualization 
        Node(
            package='rviz2', 
            executable='rviz2', 
            name="rviz2", 
            output='screen',
            condition=IfCondition(LaunchConfiguration("rviz")),
            arguments=[["-d"], [LaunchConfiguration("rviz_cfg")]]
        ),

        ExecuteProcess(
            condition=IfCondition(play_bag),
            cmd=['ros2', 'bag', 'play', mcap_path, '--storage', 'mcap', '--clock', '--delay', '5'],
            output='screen',
        ),
    ])

