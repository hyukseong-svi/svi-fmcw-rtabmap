#!/usr/bin/env python3
# FMCW UPDATES

# FMCW UPDATES
# The bag contains RGB, depth, CameraInfo, FMCW LiDAR, IMU, and TF data.
# The LiDAR-to-IMU and LiDAR-to-camera transforms are approximated by launch defaults.

import os

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, ExecuteProcess
from launch.conditions import IfCondition
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node


def generate_launch_description():
    mcap_path = LaunchConfiguration('mcap_path')
    storage_id = LaunchConfiguration('storage_id')
    play_bag = LaunchConfiguration('play_bag')
    bag_rate = LaunchConfiguration('bag_rate')
    start_offset = LaunchConfiguration('start_offset')
    clock_frequency = LaunchConfiguration('clock_frequency')
    use_sim_time = LaunchConfiguration('use_sim_time')
    lidar_topic = LaunchConfiguration('lidar_topic')
    rgb_topic = LaunchConfiguration('rgb_topic')
    camera_info_topic = LaunchConfiguration('camera_info_topic')
    depth_topic = LaunchConfiguration('depth_topic')
    imu_topic = LaunchConfiguration('imu_topic')
    filtered_imu_topic = LaunchConfiguration('filtered_imu_topic')
    tf_topic = LaunchConfiguration('tf_topic')
    tf_static_topic = LaunchConfiguration('tf_static_topic')
    frame_id = LaunchConfiguration('frame_id')
    camera_frame_id = LaunchConfiguration('camera_frame_id')
    imu_frame_id = LaunchConfiguration('imu_frame_id')
    odom_frame_id = LaunchConfiguration('odom_frame_id')
    database_path = LaunchConfiguration('database_path')
# FMCW UPDATES

    fmcw_parameters = {
        'Icp/FMCWVelocityWeight': '2.0',
        'Icp/FMCWVelocitySigma': '0.1',
        'Icp/FMCWPolarizationWeight': '0.25',
        'Icp/FMCWPolarizationSigma': '0.2',
    }

    common_parameters = {
        'use_sim_time': use_sim_time,
        'qos': 1,
        'frame_id': frame_id,
        'odom_frame_id': odom_frame_id,
        'subscribe_imu': True,
        'subscribe_scan_cloud': True,
        'approx_sync': True,
        'queue_size': 300,
        'wait_for_transform': 0.2,
        'Reg/Force3DoF': 'false',
    }

    odometry_remappings = [
        ('scan_cloud', lidar_topic),
        ('imu', filtered_imu_topic),
    ]
    sensor_remappings = odometry_remappings + [
        ('rgb/image', rgb_topic),
        ('rgb/camera_info', camera_info_topic),
        ('depth/image', depth_topic),
    ]

    imu_filter = Node(
        package='imu_complementary_filter',
        executable='complementary_filter_node',
        name='imu_filter',
        output='screen',
        parameters=[
            {
                'use_sim_time': use_sim_time,
                'use_mag': False,
                'world_frame': 'enu',
                'publish_tf': False,
            },
        ],
        remappings=[
            ('imu/data_raw', imu_topic),
            ('imu/data', filtered_imu_topic),
        ],
    )

    imu_mount_tf = Node(
        package='tf2_ros',
        executable='static_transform_publisher',
        name='imu_mount_tf',
        output='screen',
        arguments=[
            '--x', LaunchConfiguration('imu_tf_x'),
            '--y', LaunchConfiguration('imu_tf_y'),
            '--z', LaunchConfiguration('imu_tf_z'),
            '--roll', LaunchConfiguration('imu_tf_roll'),
            '--pitch', LaunchConfiguration('imu_tf_pitch'),
            '--yaw', LaunchConfiguration('imu_tf_yaw'),
            '--frame-id', frame_id,
            '--child-frame-id', imu_frame_id,
        ],
        parameters=[{'use_sim_time': use_sim_time}],
    )

    camera_mount_tf = Node(
        package='tf2_ros',
        executable='static_transform_publisher',
        name='camera_mount_tf',
        output='screen',
        arguments=[
            '--x', LaunchConfiguration('camera_tf_x'),
            '--y', LaunchConfiguration('camera_tf_y'),
            '--z', LaunchConfiguration('camera_tf_z'),
            '--roll', LaunchConfiguration('camera_tf_roll'),
            '--pitch', LaunchConfiguration('camera_tf_pitch'),
            '--yaw', LaunchConfiguration('camera_tf_yaw'),
            '--frame-id', frame_id,
            '--child-frame-id', camera_frame_id,
        ],
        parameters=[{'use_sim_time': use_sim_time}],
    )

    icp_odometry = Node(
        package='rtabmap_odom',
        executable='icp_odometry',
        name='icp_odometry',
        output='screen',
        parameters=[
# FMCW UPDATES
            common_parameters,
            fmcw_parameters,
            {
                'wait_imu_to_init': True,
                'publish_tf': False,
                'deskewing': True,
                'scan_voxel_size': 0.1,
                'Icp/PointToPlane': 'true',
                'Icp/Iterations': '30',
                'Icp/MaxCorrespondenceDistance': '1.0',
                'Odom/Strategy': '0',
            },
        ],
        remappings=odometry_remappings + [
            ('odom', '/icp_odometry/odom'),
        ],
    )

    rtabmap = Node(
        package='rtabmap_slam',
        executable='rtabmap',
        name='rtabmap',
        output='screen',
        arguments=['--delete_db_on_start'],
        parameters=[
# FMCW UPDATES
            common_parameters,
            fmcw_parameters,
            {
                'map_frame_id': 'map',
                'odom_frame_id': '',
                'database_path': database_path,
                'subscribe_odom': True,
                'subscribe_rgb': True,
                'subscribe_depth': True,
                'subscribe_scan_cloud': True,
                'subscribe_imu': False,
                'approx_sync': True,
                'approx_sync_max_interval': 0.5,
                'Reg/Strategy': '2',
                'Grid/Sensor': '0',
                'Grid/3D': 'true',
                'RGBD/NeighborLinkRefining': 'true',
                'RGBD/ProximityBySpace': 'true',
                'RGBD/ProximityPathMaxNeighbors': '1',
            },
        ],
        remappings=sensor_remappings + [
            ('odom', '/icp_odometry/odom'),
        ],
    )

    rtabmap_viz = Node(
        condition=IfCondition(LaunchConfiguration('rtabmap_viz')),
        package='rtabmap_viz',
        executable='rtabmap_viz',
        name='rtabmap_viz',
        output='screen',
        parameters=[
            {
                'use_sim_time': use_sim_time,
                'frame_id': frame_id,
                'odom_frame_id': '',
                'subscribe_rgb': True,
                'subscribe_depth': True,
                'subscribe_scan_cloud': True,
                'subscribe_imu': False,
                'approx_sync': True,
                'approx_sync_max_interval': 0.5,
                'queue_size': 30,
            },
            {
                'subscribe_odom': True,
                'subscribe_odom_info': True,
            },
        ],
        remappings=sensor_remappings + [
            ('odom', '/icp_odometry/odom'),
        ],
    )

    play_mcap = ExecuteProcess(
        condition=IfCondition(play_bag),
        cmd=[
            'ros2', 'bag', 'play', mcap_path,
            '--storage', storage_id,
            '--clock', clock_frequency,
            '--start-offset', start_offset,
            '--rate', bag_rate,
            '--topics',
            lidar_topic, imu_topic, rgb_topic, camera_info_topic,
            depth_topic, tf_topic, tf_static_topic,
        ],
        output='screen',
    )

    return LaunchDescription([
        DeclareLaunchArgument(
            'mcap_path',
            default_value=os.path.expanduser(
                '~/Documents/heli_20261221_AllTopics_4Scans_0.mcap'
# FMCW UPDATES
            ),
            description='Path to the Isaac Sim MCAP containing FMCW LiDAR, RGB camera, and IMU.',
        ),
        DeclareLaunchArgument(
            'storage_id',
            default_value='mcap',
            description='ROS 2 bag storage plugin (for example, mcap or sqlite3).',
        ),
        DeclareLaunchArgument(
            'play_bag',
            default_value='true',
            description='Play the bag automatically.',
        ),
        DeclareLaunchArgument(
            'bag_rate',
# FMCW UPDATES
            default_value='0.5',
            description='Bag playback rate; slower playback gives ICP more time to process each FMCW scan.',
        ),
        DeclareLaunchArgument(
            'start_offset',
            default_value='23.5',
            description='Start before the first LiDAR scan at 24.05 s so IMU data covers the full scan.',
        ),
        DeclareLaunchArgument(
            'clock_frequency',
            default_value='250',
            description='Frequency in Hz for the generated /clock topic.',
        ),
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
            description='Use the /clock published during bag playback.',
        ),
        DeclareLaunchArgument(
# FMCW UPDATES
            'lidar_topic',
            default_value='/fmcw/points',
            description='FMCW LiDAR PointCloud2 topic.',
        ),
        DeclareLaunchArgument(
            'rgb_topic',
            default_value='/drone1/camera/color/image_raw',
            description='RGB camera image topic recorded in the bag.',
        ),
        DeclareLaunchArgument(
            'camera_info_topic',
            default_value='/drone1/camera/color/camera_info',
            description='CameraInfo topic recorded in the bag.',
        ),
        DeclareLaunchArgument(
            'depth_topic',
            default_value='/drone1/camera/depth',
            description='Depth image topic recorded in the bag.',
        ),
        DeclareLaunchArgument(
            'tf_topic',
            default_value='/tf',
            description='Dynamic TF topic to replay from the bag.',
        ),
        DeclareLaunchArgument(
            'tf_static_topic',
            default_value='/tf_static',
            description='Static TF topic to replay from the bag.',
        ),
        DeclareLaunchArgument(
            'imu_topic',
            default_value='/imu',
            description='Raw IMU topic from the bag.',
        ),
        DeclareLaunchArgument(
            'filtered_imu_topic',
            default_value='/imu/data_filtered',
            description='Orientation-filtered IMU topic used by ICP odometry and RTAB-Map.',
        ),
        DeclareLaunchArgument(
# FMCW UPDATES
            'frame_id',
            default_value='fmcw_lidar',
            description='FMCW LiDAR frame from the bag.',
        ),
        DeclareLaunchArgument(
            'camera_frame_id',
            default_value='camera',
            description='Camera image frame from the bag.',
        ),
        DeclareLaunchArgument(
            'imu_frame_id',
            default_value='base_link',
            description='IMU frame from the bag.',
        ),
        DeclareLaunchArgument(
            'odom_frame_id',
            default_value='world',
            description='Odometry parent frame used by ICP.',
        ),
        DeclareLaunchArgument(
            'database_path',
            default_value=os.path.expanduser(
                '~/.ros/heli_20261221_AllTopics_4Scans_0.db'
            ),
            description='RTAB-Map database path.',
        ),
        DeclareLaunchArgument(
            'rtabmap_viz',
            default_value='true',
            description='Launch the RTAB-Map visualizer.',
        ),
        DeclareLaunchArgument(
            'imu_tf_x', default_value='0.0',
            description='Approximate IMU x offset from the LiDAR frame (m).',
        ),
        DeclareLaunchArgument(
            'imu_tf_y', default_value='0.0',
            description='Approximate IMU y offset from the LiDAR frame (m).',
        ),
        DeclareLaunchArgument(
            'imu_tf_z', default_value='0.0',
            description='Approximate IMU z offset from the LiDAR frame (m).',
        ),
        DeclareLaunchArgument(
            'imu_tf_roll', default_value='0.0',
            description='Approximate IMU roll relative to the LiDAR frame (rad).',
        ),
        DeclareLaunchArgument(
            'imu_tf_pitch', default_value='0.0',
            description='Approximate IMU pitch relative to the LiDAR frame (rad).',
        ),
        DeclareLaunchArgument(
            'imu_tf_yaw', default_value='0.0',
            description='Approximate IMU yaw relative to the LiDAR frame (rad).',
        ),
        DeclareLaunchArgument(
            'camera_tf_x', default_value='0.0',
            description='Approximate camera x offset from the LiDAR frame (m).',
        ),
        DeclareLaunchArgument(
            'camera_tf_y', default_value='0.0',
            description='Approximate camera y offset from the LiDAR frame (m).',
        ),
        DeclareLaunchArgument(
            'camera_tf_z', default_value='0.0',
            description='Approximate camera z offset from the LiDAR frame (m).',
        ),
        DeclareLaunchArgument(
            'camera_tf_roll', default_value='0.0',
            description='Approximate camera roll relative to the LiDAR frame (rad).',
        ),
        DeclareLaunchArgument(
            'camera_tf_pitch', default_value='0.0',
            description='Approximate camera pitch relative to the LiDAR frame (rad).',
        ),
        DeclareLaunchArgument(
            'camera_tf_yaw', default_value='0.0',
            description='Approximate camera yaw relative to the LiDAR frame (rad).',
        ),
        imu_filter,
        imu_mount_tf,
        camera_mount_tf,
        icp_odometry,
        rtabmap,
        rtabmap_viz,
        play_mcap,
    ])
