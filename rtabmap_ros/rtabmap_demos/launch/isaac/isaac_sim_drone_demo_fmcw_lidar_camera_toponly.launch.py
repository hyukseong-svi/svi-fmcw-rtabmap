#!/usr/bin/env python3
# FMCW UPDATES

import os

from ament_index_python.packages import get_package_share_directory
from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, ExecuteProcess
from launch.conditions import IfCondition
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node


def generate_launch_description():
    use_sim_time = LaunchConfiguration('use_sim_time')
    mcap_path = LaunchConfiguration('mcap_path')
    play_bag = LaunchConfiguration('play_bag')
    bag_rate = LaunchConfiguration('bag_rate')
    start_offset = LaunchConfiguration('start_offset')
    lidar_topic = LaunchConfiguration('lidar_topic')
    rgb_topic = LaunchConfiguration('rgb_topic')
    depth_topic = LaunchConfiguration('depth_topic')
    camera_info_topic = LaunchConfiguration('camera_info_topic')
    imu_topic = LaunchConfiguration('imu_topic')
    tf_topic = LaunchConfiguration('tf_topic')
    tf_static_topic = LaunchConfiguration('tf_static_topic')
    clock_topic = LaunchConfiguration('clock_topic')
    frame_id = LaunchConfiguration('frame_id')
    odom_frame_id = LaunchConfiguration('odom_frame_id')
    map_frame_id = LaunchConfiguration('map_frame_id')
    database_path = LaunchConfiguration('database_path')
    save_raw_scans = LaunchConfiguration('save_raw_scans')

    rtabmap_parameters = {
        'use_sim_time': use_sim_time,
        'frame_id': frame_id,
        'odom_frame_id': odom_frame_id,
        'map_frame_id': map_frame_id,
        'database_path': database_path,
        'publish_tf': True,
        'qos': 2,
        'qos_scan': 2,
        'qos_odom': 2,
        'subscribe_odom': False,
        'subscribe_scan_cloud': True,
        'subscribe_scan': False,
        'subscribe_rgb': False,
        'subscribe_depth': False,
        'subscribe_rgbd': False,
        'subscribe_imu': False,
        'subscribe_odom_info': False,
        'approx_sync': False,
        'wait_for_transform': 0.5,
        'Reg/Strategy': '1',
        'Reg/Force3DoF': 'false',
        'RGBD/NeighborLinkRefining': 'false',
        'RGBD/ProximityBySpace': 'false',
        'RGBD/ProximityPathMaxNeighbors': '0',
        'Icp/VoxelSize': '0.1',
        'Icp/MaxCorrespondenceDistance': '0.5',
        'Icp/MaxTranslation': '8.0',
        'Icp/PointToPlane': 'true',
        'Icp/Iterations': '30',
        'Grid/Sensor': '0',
        'Grid/3D': 'true',
        'Grid/RayTracing': 'true',
        'Grid/CellSize': '0.1',
        'Grid/RangeMax': '35.0',
        'Mem/IncrementalMemory': 'true',
        'cloud_output_voxelized': True,
    }

    rtabmap_remappings = [('scan_cloud', lidar_topic)]

    rtabmap = Node(
        package='rtabmap_slam',
        executable='rtabmap',
        name='rtabmap',
        output='screen',
        parameters=[rtabmap_parameters],
        remappings=rtabmap_remappings,
        arguments=['--delete_db_on_start'],
    )

    map_assembler = Node(
        package='rtabmap_util',
        executable='map_assembler',
        name='map_assembler',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'rtabmap': 'rtabmap',
            'initialize_from_rtabmap_timeout': 0.0,
            'latch': True,
            'Grid/Sensor': '0',
            'Grid/3D': 'true',
            'Grid/RayTracing': 'true',
            'Grid/CellSize': '0.1',
            'Grid/RangeMax': '35.0',
        }],
        remappings=[
            ('mapData', '/mapData'),
            ('cloud_map', LaunchConfiguration('final_cloud_topic')),
        ],
    )

    field_cloud_assembler = Node(
        package='rtabmap_util',
        executable='point_cloud_assembler',
        name='field_cloud_assembler',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'fixed_frame_id': map_frame_id,
            'frame_id': map_frame_id,
            'max_clouds': LaunchConfiguration('field_cloud_max_scans'),
            'circular_buffer': True,
            'qos': 2,
            'wait_for_transform': 0.5,
        }],
        remappings=[
            ('cloud', lidar_topic),
            ('assembled_cloud', LaunchConfiguration('field_cloud_topic')),
        ],
    )

    raw_scan_saver = Node(
        condition=IfCondition(save_raw_scans),
        package='rtabmap_demos',
        executable='save_fmcw_scans_to_pcd.py',
        name='fmcw_scan_pcd_saver',
        output='screen',
        parameters=[{
            'cloud_topic': lidar_topic,
            'mcap_path': mcap_path,
            'output_dir': LaunchConfiguration('raw_scan_output_dir'),
        }],
    )

    rviz_cfg = os.path.join(
        get_package_share_directory('rtabmap_demos'),
        'config',
        'isaac_fmcw_tf_mapping_sensor.rviz',
    )

    rtabmap_viz = Node(
        condition=IfCondition(LaunchConfiguration('rtabmap_viz')),
        package='rtabmap_viz',
        executable='rtabmap_viz',
        name='rtabmap_viz',
        output='screen',
        parameters=[rtabmap_parameters],
        remappings=rtabmap_remappings,
    )

    rviz = Node(
        condition=IfCondition(LaunchConfiguration('rviz')),
        package='rviz2',
        executable='rviz2',
        name='rviz',
        output='screen',
        arguments=['-d', rviz_cfg],
        parameters=[{'use_sim_time': use_sim_time}],
    )

    rgb_image_view = Node(
        package='rqt_image_view',
        executable='rqt_image_view',
        name='rgb_image_view',
        arguments=[rgb_topic],
        output='screen',
    )

    depth_image_view = Node(
        package='rqt_image_view',
        executable='rqt_image_view',
        name='depth_image_view',
        arguments=[depth_topic],
        output='screen',
    )

    sensor_frame_marker = Node(
        condition=IfCondition(LaunchConfiguration('rviz')),
        package='rtabmap_demos',
        executable='publish_sensor_frame_marker.py',
        name='sensor_frame_marker',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'sensor_frame': frame_id,
            'fixed_frame': map_frame_id,
        }],
    )

    play_mcap = ExecuteProcess(
        condition=IfCondition(play_bag),
        cmd=[
            'ros2', 'bag', 'play', mcap_path,
            '--storage', 'mcap',
            '--start-offset', start_offset,
            '--rate', bag_rate,
            '--disable-keyboard-controls',
            '--topics',
            lidar_topic, rgb_topic, depth_topic, camera_info_topic,
            imu_topic, tf_topic, tf_static_topic, clock_topic,
        ],
        output='screen',
    )

    return LaunchDescription([
        DeclareLaunchArgument('use_sim_time', default_value='true'),
        DeclareLaunchArgument(
            'mcap_path',
            default_value=os.path.expanduser(
                '~/Documents/1223_FMCW_WaterTower_Continuous_TopOnly_0.mcap'
                #'~/Documents/1229_WaterTowerTop_ToF_Continuous_0.mcap'
            ),
            description='Continuous TopOnly FMCW Water Tower MCAP.',
        ),
        DeclareLaunchArgument('play_bag', default_value='true'),
        DeclareLaunchArgument('bag_rate', default_value='5.0'),
        DeclareLaunchArgument('start_offset', default_value='0.0'),
        DeclareLaunchArgument('lidar_topic', default_value='/fmcw/points'),
        DeclareLaunchArgument(
            'rgb_topic',
            default_value='/drone1/camera/color/image_raw',
            description='RGB camera image topic.',
        ),
        DeclareLaunchArgument(
            'depth_topic',
            default_value='/drone1/camera/depth',
            description='Depth camera image topic.',
        ),
        DeclareLaunchArgument(
            'camera_info_topic',
            default_value='/drone1/camera/color/camera_info',
            description='RGB camera calibration topic.',
        ),
        DeclareLaunchArgument('imu_topic', default_value='/drone1/sensors/imu'),
        DeclareLaunchArgument('tf_topic', default_value='/tf'),
        DeclareLaunchArgument('tf_static_topic', default_value='/tf_static'),
        DeclareLaunchArgument('clock_topic', default_value='/clock'),
        DeclareLaunchArgument('frame_id', default_value='fmcw_lidar'),
        DeclareLaunchArgument('odom_frame_id', default_value='world'),
        DeclareLaunchArgument('map_frame_id', default_value='map'),
        DeclareLaunchArgument(
            'database_path',
            default_value=os.path.expanduser(
                '~/.ros/1223_FMCW_WaterTower_Continuous_TopOnly_0.db'
            ),
        ),
        DeclareLaunchArgument(
            'final_cloud_topic',
            default_value='/rtabmap/cloud_map',
        ),
        DeclareLaunchArgument(
            'field_cloud_topic',
            default_value='/field_cloud_map',
        ),
        DeclareLaunchArgument('field_cloud_max_scans', default_value='100'),
        DeclareLaunchArgument(
            'raw_scan_output_dir',
            default_value=os.path.expanduser('~/Documents/fmcw_scan_pcd'),
            description='Directory for one raw PCD file per FMCW scan.',
        ),
        DeclareLaunchArgument(
            'save_raw_scans',
            default_value='false',
            description='Read the MCAP and export every FMCW scan to a PCD file.',
        ),
        DeclareLaunchArgument('rtabmap_viz', default_value='true'),
        DeclareLaunchArgument('rviz', default_value='true'),
        rtabmap,
        map_assembler,
        field_cloud_assembler,
        raw_scan_saver,
        rtabmap_viz,
        sensor_frame_marker,
        rviz,
        rgb_image_view,
        depth_image_view,
        play_mcap,
    ])
