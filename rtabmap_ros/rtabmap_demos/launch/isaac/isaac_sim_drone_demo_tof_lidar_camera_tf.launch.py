#!/usr/bin/env python3
# FMCW UPDATES

import os

from ament_index_python.packages import get_package_share_directory
from launch import LaunchDescription
from launch.actions import (
    DeclareLaunchArgument,
    EmitEvent,
    ExecuteProcess,
    RegisterEventHandler,
)
from launch.conditions import IfCondition
from launch.event_handlers import OnProcessExit
from launch.events import Shutdown
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node
from launch_ros.parameter_descriptions import ParameterValue


def generate_launch_description():
    use_sim_time = LaunchConfiguration('use_sim_time')
    mcap_path = LaunchConfiguration('mcap_path')
    play_bag = LaunchConfiguration('play_bag')
    bag_rate = LaunchConfiguration('bag_rate')
    idle_timeout = LaunchConfiguration('sensor_idle_timeout')
    final_cloud_topic = LaunchConfiguration('final_cloud_topic')
    field_cloud_topic = LaunchConfiguration('field_cloud_topic')
    field_cloud_frame_id = LaunchConfiguration('field_cloud_frame_id')
    field_cloud_max_scans = LaunchConfiguration('field_cloud_max_scans')
    final_cloud_path = LaunchConfiguration('final_cloud_path')
    database_path = LaunchConfiguration('database_path')
    frame_id = LaunchConfiguration('frame_id')
    odom_frame_id = LaunchConfiguration('odom_frame_id')
    map_frame_id = LaunchConfiguration('map_frame_id')
# FMCW UPDATES
    fmcw_velocity_weight = LaunchConfiguration('fmcw_velocity_weight')
    fmcw_velocity_sigma = LaunchConfiguration('fmcw_velocity_sigma')
    fmcw_polarization_weight = LaunchConfiguration('fmcw_polarization_weight')
    fmcw_polarization_sigma = LaunchConfiguration('fmcw_polarization_sigma')

    rgb_topic = LaunchConfiguration('rgb_topic')
    depth_topic = LaunchConfiguration('depth_topic')
    camera_info_topic = LaunchConfiguration('camera_info_topic')
    lidar_topic = LaunchConfiguration('lidar_topic')
    imu_topic = LaunchConfiguration('imu_topic')
    tf_topic = LaunchConfiguration('tf_topic')
    tf_static_topic = LaunchConfiguration('tf_static_topic')
    clock_topic = LaunchConfiguration('clock_topic')
    enable_rgbd = LaunchConfiguration('enable_rgbd')
    start_offset = LaunchConfiguration('start_offset')
    rgbd_topic = '/camera/rgbd_image'

    parameters = {
        'frame_id': frame_id,
        'odom_frame_id': odom_frame_id,
        'map_frame_id': map_frame_id,
        'database_path': database_path,
        'use_sim_time': use_sim_time,
        'publish_tf': True,
        'qos': 2,
        'qos_image': 2,
        'qos_camera_info': 2,
        'qos_scan': 2,
        'qos_odom': 2,
        'subscribe_rgbd': ParameterValue(enable_rgbd, value_type=bool),
        'subscribe_rgb': False,
        'subscribe_depth': False,
        'subscribe_scan_cloud': True,
        'subscribe_odom_info': False,
        'approx_sync': True,
        'approx_sync_max_interval': 0.2,
        'topic_queue_size': 30,
        'sync_queue_size': 30,
        'qos_image': 2,
        'qos_camera_info': 2,
        'qos_scan': 2,
        'Reg/Strategy': '1',
        'Reg/Force3DoF': 'false',
        'RGBD/NeighborLinkRefining': 'true',
        'RGBD/ProximityBySpace': 'true',
# FMCW UPDATES
        'RGBD/ProximityPathMaxNeighbors': '0',
        'RGBD/AngularUpdate': '0.05',
        'RGBD/LinearUpdate': '0.05',
        'Mem/NotLinkedNodesKept': 'false',
        'Mem/IncrementalMemory': 'true',
        'Icp/VoxelSize': '0.1',
        'Icp/MaxCorrespondenceDistance': '0.5',
        'Grid/3D': 'true',
        'Grid/RayTracing': 'true',
        'Grid/CellSize': '0.1',
        'Grid/RangeMax': '80.0',
    }

    rtabmap_remappings = [
        ('rgbd_image', rgbd_topic),
        ('scan_cloud', lidar_topic),
    ]

    config_rviz = os.path.join(
        get_package_share_directory('rtabmap_demos'),
        'config',
        'isaac_sim_drone_demo_mcap3.rviz',
    )

    field_cloud_assembler = Node(
        package='rtabmap_util',
        executable='point_cloud_assembler',
        name='field_cloud_assembler',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'fixed_frame_id': field_cloud_frame_id,
            'frame_id': field_cloud_frame_id,
            'max_clouds': field_cloud_max_scans,
            'circular_buffer': True,
            'qos': 2,
            'wait_for_transform': 0.2,
        }],
        remappings=[
            ('cloud', lidar_topic),
            ('assembled_cloud', field_cloud_topic),
        ],
    )

    save_point_cloud = Node(
        package='rtabmap_demos',
        executable='save_point_cloud_when_idle.py',
        name='save_point_cloud_when_idle',
        output='screen',
        parameters=[{
            'use_sim_time': False,
            'idle_timeout': idle_timeout,
            'cloud_topic': field_cloud_topic,
            'rgb_topic': rgb_topic,
            'depth_topic': depth_topic,
            'camera_info_topic': camera_info_topic,
            'lidar_topic': lidar_topic,
            'imu_topic': imu_topic,
            'output_path': final_cloud_path,
        }],
    )

    return LaunchDescription([
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
            description='Use the /clock generated during MCAP playback.',
        ),
        DeclareLaunchArgument(
            'mcap_path',
            default_value=os.path.expanduser(
                #'~/Documents/Test_1222_ToF_LiDAR_CameraTF_0.mcap'
                '~/Documents/1229_WaterTower_TopOnly_ToF_Continuous_0.mcap'
                #'~/Documents/1229_WaterTowerTop_ToF_Continuous_0.mcap'
            ),
            description='ToF camera and LiDAR MCAP path.',
        ),
        DeclareLaunchArgument(
            'play_bag',
            default_value='true',
            description='Play the selected sensor and TF topics automatically.',
        ),
        DeclareLaunchArgument(
            'bag_rate',
            default_value='5.0',
            description='MCAP playback rate.',
        ),
        DeclareLaunchArgument(
            'rtabmap_viz',
            default_value='true',
            description='Launch the RTAB-Map visualization window.',
        ),
        DeclareLaunchArgument(
            'rviz',
            default_value='true',
            description='Launch RViz.',
        ),
        DeclareLaunchArgument(
            'rviz_cfg',
            default_value=config_rviz,
            description='RViz configuration path.',
        ),
        DeclareLaunchArgument(
            'sensor_idle_timeout',
            default_value='10.0',
            description='Save the final cloud after this long without sensor data.',
        ),
        DeclareLaunchArgument(
            'final_cloud_topic',
            default_value='/final_cloud_map',
            description='RTAB-Map occupancy-map cloud topic.',
        ),
        DeclareLaunchArgument(
            'field_cloud_topic',
            default_value='/field_cloud_map',
            description='Full-resolution assembled sensor cloud, retaining input point fields.',
        ),
        DeclareLaunchArgument(
            'field_cloud_frame_id',
            default_value='rtabmap_map',
            description='Fixed frame for the full-resolution field-preserving cloud.',
        ),
        DeclareLaunchArgument(
            'field_cloud_max_scans',
            default_value='1000',
            description='Maximum sensor scans retained in the field-preserving cloud.',
        ),
        DeclareLaunchArgument(
            'final_cloud_path',
            default_value=os.path.expanduser(
                '~/Documents/Test_1222_ToF_LiDAR_CameraTF_0_final_point_cloud.pcd'
            ),
            description='Output path for the final PCD file.',
        ),
        DeclareLaunchArgument(
            'database_path',
            default_value=os.path.expanduser(
                '~/.ros/Test_1222_ToF_LiDAR_CameraTF_0.db'
            ),
            description='RTAB-Map database path.',
        ),
        DeclareLaunchArgument(
            'frame_id',
            default_value='drone_base_link',
            description='RTAB-Map sensor frame.',
        ),
        DeclareLaunchArgument(
            'odom_frame_id',
            default_value='map',
            description='RTAB-Map odometry frame.',
        ),
        DeclareLaunchArgument(
            'map_frame_id',
            default_value='rtabmap_map',
            description='RTAB-Map map frame.',
        ),
        DeclareLaunchArgument(
            'fmcw_velocity_weight',
            default_value='0.0',
            description='FMCW radial-velocity ICP weight; zero disables it.',
# FMCW UPDATES
        ),
        DeclareLaunchArgument(
            'fmcw_velocity_sigma',
            default_value='0.1',
            description='FMCW radial-velocity ICP sigma.',
        ),
        DeclareLaunchArgument(
            'fmcw_polarization_weight',
            default_value='0.0',
            description='FMCW polarization ICP weight; zero disables it.',
        ),
        DeclareLaunchArgument(
            'fmcw_polarization_sigma',
            default_value='0.2',
            description='FMCW polarization ICP sigma.',
        ),
        DeclareLaunchArgument(
            'rgb_topic',
            default_value='/drone1/camera/color/image_raw',
            description='RGB camera image topic.',
        ),
        DeclareLaunchArgument(
            'depth_topic',
            default_value='/drone1/camera/depth',
            description='ToF depth image topic.',
        ),
        DeclareLaunchArgument(
            'camera_info_topic',
            default_value='/drone1/camera/color/camera_info',
            description='RGB camera calibration topic.',
        ),
        DeclareLaunchArgument(
            'lidar_topic',
            default_value='/drone1/lidar/pointcloud',
            description='LiDAR point cloud topic.',
        ),
        DeclareLaunchArgument(
            'imu_topic',
            default_value='/drone1/sensors/imu',
            description='IMU topic monitored for sensor activity.',
        ),
        DeclareLaunchArgument(
            'tf_topic',
            default_value='/tf',
            description='Dynamic transform topic.',
        ),
        DeclareLaunchArgument(
            'tf_static_topic',
            default_value='/tf_static',
            description='Static camera and LiDAR extrinsics topic.',
        ),
        DeclareLaunchArgument(
            'clock_topic',
            default_value='/clock',
            description='Recorded simulation clock topic.',
        ),
        DeclareLaunchArgument(
            'enable_rgbd',
            default_value='true',
            description='Synchronize RGB-D camera data into RTAB-Map.',
        ),
        DeclareLaunchArgument(
            'start_offset',
            default_value='0.0',
            description='Bag start offset so /tf_static is not skipped.',
        ),
        Node(
            condition=IfCondition(enable_rgbd),
            package='rtabmap_sync',
            executable='rgbd_sync',
            name='rgbd_sync',
            output='screen',
            parameters=[{
                'use_sim_time': use_sim_time,
                'approx_sync': True,
                'approx_sync_max_interval': 0.05,
                'qos': 2,
                'qos_camera_info': 2,
                'image_transport': 'raw',
                'depth_transport': 'raw',
            }],
            remappings=[
                ('rgb/image', rgb_topic),
                ('depth/image', depth_topic),
                ('rgb/camera_info', camera_info_topic),
                ('rgbd_image', rgbd_topic),
            ],
        ),
        Node(
            package='rtabmap_slam',
            executable='rtabmap',
            name='rtabmap',
            output='screen',
            parameters=[parameters],
            remappings=rtabmap_remappings,
            arguments=['--delete_db_on_start'],
        ),
        Node(
            package='rtabmap_util',
            executable='map_assembler',
            name='map_assembler',
            output='screen',
            parameters=[{
                'use_sim_time': use_sim_time,
                'rtabmap': 'rtabmap',
                'initialize_from_rtabmap_timeout': 0.0,
                'latch': True,
                'Grid/3D': 'true',
                'Grid/RayTracing': 'true',
                'Grid/CellSize': '0.1',
                'Grid/RangeMax': '80.0',
            }],
            remappings=[
                ('mapData', '/mapData'),
                ('cloud_map', final_cloud_topic),
            ],
        ),
        field_cloud_assembler,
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
        Node(
            condition=IfCondition(LaunchConfiguration('rtabmap_viz')),
            package='rtabmap_viz',
            executable='rtabmap_viz',
            name='rtabmap_viz',
            output='screen',
            parameters=[parameters],
            remappings=rtabmap_remappings,
        ),
        Node(
            package='rviz2',
            executable='rviz2',
            name='rviz2',
            output='screen',
            condition=IfCondition(LaunchConfiguration('rviz')),
            arguments=['-d', LaunchConfiguration('rviz_cfg')],
        ),
        ExecuteProcess(
            condition=IfCondition(play_bag),
            cmd=[
                'ros2', 'bag', 'play', mcap_path,
                '--storage', 'mcap',
                '--start-offset', start_offset,
                '--rate', bag_rate,
                '--topics',
                rgb_topic, depth_topic, camera_info_topic, lidar_topic, imu_topic,
                tf_topic, tf_static_topic, clock_topic,
            ],
            output='screen',
        ),
    ])
