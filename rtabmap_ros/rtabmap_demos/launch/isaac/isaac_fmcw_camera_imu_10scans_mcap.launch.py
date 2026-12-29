#!/usr/bin/env python3
# FMCW UPDATES

import os

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, ExecuteProcess
from launch.conditions import IfCondition
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node


def generate_launch_description():
    mcap_path = LaunchConfiguration('mcap_path')
    play_bag = LaunchConfiguration('play_bag')
    bag_rate = LaunchConfiguration('bag_rate')
    use_sim_time = LaunchConfiguration('use_sim_time')
    lidar_topic = LaunchConfiguration('lidar_topic')
    rgb_topic = LaunchConfiguration('rgb_topic')
    depth_topic = LaunchConfiguration('depth_topic')
    camera_info_topic = LaunchConfiguration('camera_info_topic')
    imu_topic = LaunchConfiguration('imu_topic')
    filtered_imu_topic = LaunchConfiguration('filtered_imu_topic')
    tf_static_topic = LaunchConfiguration('tf_static_topic')
    clock_topic = LaunchConfiguration('clock_topic')
    frame_id = LaunchConfiguration('frame_id')
    odom_frame_id = LaunchConfiguration('odom_frame_id')
    database_path = LaunchConfiguration('database_path')
    odom_topic = '/icp_odometry/odom'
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
        'approx_sync_max_interval': 1.0,
        'wait_for_transform': 0.2,
        'Reg/Force3DoF': 'false',
    }

    sensor_remappings = [
        ('scan_cloud', lidar_topic),
        ('imu', filtered_imu_topic),
        ('rgb/image', rgb_topic),
        ('rgb/camera_info', camera_info_topic),
        ('depth/image', depth_topic),
        ('odom', odom_topic),
    ]

    rtabmap_remappings = [
        ('scan_cloud', '/icp_odometry/odom_deskewed_input_scan'),
        ('imu', filtered_imu_topic),
        ('rgb/image', rgb_topic),
        ('rgb/camera_info', camera_info_topic),
        ('depth/image', depth_topic),
        ('odom', odom_topic),
    ]

    lidar_mount_tf = Node(
        package='tf2_ros',
        executable='static_transform_publisher',
        name='lidar_mount_tf',
        output='screen',
        arguments=[
            '--x', '0.2',
            '--y', '0.0',
            '--z', '0.0',
            '--roll', '0.0',
            '--pitch', '0.0',
            '--yaw', '0.0',
# FMCW UPDATES
            '--frame-id', 'drone_base_link',
            '--child-frame-id', 'fmcw_lidar',
        ],
        parameters=[{'use_sim_time': use_sim_time}],
    )

    imu_filter = Node(
        package='imu_complementary_filter',
        executable='complementary_filter_node',
        name='imu_filter',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'use_mag': False,
            'world_frame': 'enu',
            'publish_tf': False,
            'qos_overrides./drone1/sensors/imu.subscription.reliability': 'best_effort',
        }],
        remappings=[
            ('imu/data_raw', imu_topic),
            ('imu/data', filtered_imu_topic),
        ],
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
                'imu_queue_size': 1000,
                'publish_tf': True,
                'deskewing': True,
                'deskewing_imu': True,
                'scan_voxel_size': 0.1,
                'Icp/PointToPlane': 'false',
                'Icp/Iterations': '30',
                'Icp/MaxCorrespondenceDistance': '5.0',
                'Icp/MaxTranslation': '5.0',
                'Odom/Strategy': '0',
                'Odom/GuessSmoothingDelay': '0',
            },
        ],
        remappings=[
            ('scan_cloud', lidar_topic),
            ('imu', filtered_imu_topic),
            ('odom', odom_topic),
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
                'Grid/CellSize': '0.1',
                'Grid/RangeMax': '35.0',
                'RGBD/NeighborLinkRefining': 'true',
                'RGBD/ProximityBySpace': 'true',
            },
        ],
        remappings=rtabmap_remappings,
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
            'odom_frame_id': '',
            'subscribe_rgb': True,
            'subscribe_depth': True,
            'subscribe_scan_cloud': True,
            'subscribe_odom': True,
            'subscribe_odom_info': True,
            'approx_sync': True,
            'approx_sync_max_interval': 0.5,
            'queue_size': 30,
        }],
        remappings=rtabmap_remappings,
    )

    # Replay the recorded /clock: its sensor time spans 136 s, unlike the 1348 s bag timeline.
    play_mcap = ExecuteProcess(
        condition=IfCondition(play_bag),
        cmd=[
            'ros2', 'bag', 'play', mcap_path,
            '--storage', 'mcap',
            '--rate', bag_rate,
            '--topics',
            lidar_topic, rgb_topic, depth_topic, camera_info_topic, imu_topic,
            tf_static_topic, clock_topic,
        ],
        output='screen',
    )

    return LaunchDescription([
        DeclareLaunchArgument(
            'mcap_path',
# FMCW UPDATES
            default_value=os.path.expanduser(
                '~/Documents/Test_1222_FMCW_10Scans_0.mcap'
            ),
            description='FMCW LiDAR, camera, and IMU MCAP recording.',
        ),
        DeclareLaunchArgument(
            'play_bag',
            default_value='true',
            description='Play the selected sensor, TF, and recorded clock topics.',
        ),
        DeclareLaunchArgument(
            'bag_rate',
            default_value='1.0',
            description='MCAP storage playback rate.',
        ),
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
            description='Use the recorded /clock topic.',
        ),
        DeclareLaunchArgument(
            'rtabmap_viz',
            default_value='true',
            description='Launch the RTAB-Map visualization window.',
        ),
        DeclareLaunchArgument(
            'database_path',
# FMCW UPDATES
            default_value=os.path.expanduser(
                '~/.ros/Test_1222_FMCW_10Scans_0.db'
            ),
            description='RTAB-Map database path.',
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
        DeclareLaunchArgument(
            'imu_topic',
            default_value='/drone1/sensors/imu',
            description='Raw IMU topic whose frame is connected by recorded TF.',
        ),
        DeclareLaunchArgument(
            'filtered_imu_topic',
            default_value='/imu/data_filtered',
            description='Orientation-filtered IMU topic used for ICP deskewing.',
        ),
        DeclareLaunchArgument(
            'tf_static_topic',
            default_value='/tf_static',
            description='Static camera and IMU frame transforms recorded in the bag.',
        ),
        DeclareLaunchArgument(
            'clock_topic',
            default_value='/clock',
            description='Recorded simulation clock topic.',
        ),
        DeclareLaunchArgument(
            'frame_id',
            default_value='drone_base_link',
            description='Vehicle base frame used by ICP odometry.',
        ),
        DeclareLaunchArgument(
            'odom_frame_id',
            default_value='world',
            description='ICP odometry parent frame.',
        ),
        lidar_mount_tf,
        imu_filter,
        icp_odometry,
        rtabmap,
        rtabmap_viz,
        play_mcap,
    ])
