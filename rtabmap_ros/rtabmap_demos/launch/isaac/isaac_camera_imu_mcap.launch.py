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
    storage_id = LaunchConfiguration('storage_id')
    play_bag = LaunchConfiguration('play_bag')
    bag_rate = LaunchConfiguration('bag_rate')
    start_offset = LaunchConfiguration('start_offset')
    use_sim_time = LaunchConfiguration('use_sim_time')
    rgb_topic = LaunchConfiguration('rgb_topic')
    depth_topic = LaunchConfiguration('depth_topic')
    camera_info_topic = LaunchConfiguration('camera_info_topic')
    imu_topic = LaunchConfiguration('imu_topic')
    filtered_imu_topic = LaunchConfiguration('filtered_imu_topic')
    tf_static_topic = LaunchConfiguration('tf_static_topic')
    rgbd_topic = LaunchConfiguration('rgbd_topic')
    camera_frame_id = LaunchConfiguration('camera_frame_id')
    database_path = LaunchConfiguration('database_path')

    rgbd_sync = Node(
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
        }],
        remappings=[
            ('imu/data_raw', imu_topic),
            ('imu/data', filtered_imu_topic),
        ],
    )

    odom_parameters = {
        'use_sim_time': use_sim_time,
        'frame_id': camera_frame_id,
        'odom_frame_id': 'odom',
        'subscribe_rgbd': True,
        'subscribe_imu': True,
        'wait_imu_to_init': True,
        'approx_sync': True,
        'approx_sync_max_interval': 0.1,
        'queue_size': 30,
        'wait_for_transform': 0.2,
        'qos': 2,
        'qos_imu': 2,
        'publish_tf': True,
        'Odom/Strategy': '0',
    }
    odom_remappings = [
        ('rgbd_image', rgbd_topic),
        ('imu', filtered_imu_topic),
    ]

    rgbd_odometry = Node(
        package='rtabmap_odom',
        executable='rgbd_odometry',
        name='rgbd_odometry',
        output='screen',
        parameters=[odom_parameters],
        remappings=odom_remappings + [
            ('odom', '/rgbd_odometry/odom'),
        ],
    )

    rtabmap_parameters = {
        'use_sim_time': use_sim_time,
        'frame_id': camera_frame_id,
        'odom_frame_id': '',
        'map_frame_id': 'map',
        'database_path': LaunchConfiguration('database_path'),
        'subscribe_rgbd': True,
        'subscribe_odom': True,
        'subscribe_imu': True,
        'subscribe_rgb': False,
        'subscribe_depth': False,
        'subscribe_scan': False,
        'subscribe_scan_cloud': False,
        'approx_sync': True,
        'approx_sync_max_interval': 0.1,
        'queue_size': 30,
        'wait_for_transform': 0.2,
        'qos': 2,
        'qos_imu': 2,
        'Reg/Strategy': '0',
        'Reg/Force3DoF': 'false',
        'RGBD/NeighborLinkRefining': 'true',
        'RGBD/ProximityBySpace': 'true',
        'RGBD/ProximityPathMaxNeighbors': '1',
        'Grid/Sensor': '1',
        'Grid/3D': 'true',
        'Grid/RayTracing': 'true',
    }
    slam_remappings = [
        ('rgbd_image', rgbd_topic),
        ('imu', filtered_imu_topic),
        ('odom', '/rgbd_odometry/odom'),
    ]

    rtabmap = Node(
        package='rtabmap_slam',
        executable='rtabmap',
        name='rtabmap',
        output='screen',
        arguments=['--delete_db_on_start'],
        parameters=[rtabmap_parameters],
        remappings=slam_remappings,
    )

    rtabmap_viz = Node(
        condition=IfCondition(LaunchConfiguration('rtabmap_viz')),
        package='rtabmap_viz',
        executable='rtabmap_viz',
        name='rtabmap_viz',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'frame_id': camera_frame_id,
            'odom_frame_id': '',
            'subscribe_rgbd': True,
            'subscribe_odom': True,
            'subscribe_imu': True,
            'subscribe_odom_info': True,
            'approx_sync': True,
            'queue_size': 30,
            'qos': 2,
            'qos_imu': 2,
        }],
        remappings=slam_remappings,
    )

    return LaunchDescription([
        DeclareLaunchArgument(
            'mcap_path',
            default_value=os.path.expanduser(
                '~/Documents/apache_test_2_fast.mcap'
            ),
            description='MCAP containing RGB-D camera images and IMU data.',
        ),
        DeclareLaunchArgument(
            'storage_id',
            default_value='mcap',
            description='ROS 2 bag storage plugin.',
        ),
        DeclareLaunchArgument(
            'play_bag',
            default_value='true',
            description='Play the camera and IMU topics from the MCAP.',
        ),
        DeclareLaunchArgument(
            'bag_rate',
            default_value='1.0',
            description='MCAP playback rate.',
        ),
        DeclareLaunchArgument(
            'start_offset',
            default_value='0.0',
            description='Bag playback start offset in seconds.',
        ),
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
            description='Use the clock generated during bag playback.',
        ),
        DeclareLaunchArgument(
            'rgb_topic',
            default_value='/drone1/camera/color/image_raw',
            description='RGB camera image topic.',
        ),
        DeclareLaunchArgument(
            'depth_topic',
            default_value='/drone1/camera/depth',
            description='Depth camera image registered to the RGB camera.',
        ),
        DeclareLaunchArgument(
            'camera_info_topic',
            default_value='/drone1/camera/color/camera_info',
            description='RGB camera calibration topic.',
        ),
        DeclareLaunchArgument(
            'imu_topic',
            default_value='/drone1/sensors/imu',
            description='Raw IMU topic recorded in the MCAP.',
        ),
        DeclareLaunchArgument(
            'tf_static_topic',
            default_value='/tf_static',
            description='Static transforms needed to relate the camera and IMU frames.',
        ),
        DeclareLaunchArgument(
            'filtered_imu_topic',
            default_value='/imu/data_filtered',
            description='Filtered IMU topic used by visual odometry and SLAM.',
        ),
        DeclareLaunchArgument(
            'rgbd_topic',
            default_value='/camera/rgbd_image',
            description='Synchronized RGB-D image topic.',
        ),
        DeclareLaunchArgument(
            'camera_frame_id',
            default_value='camera',
            description='Camera frame recorded in the RGB-D messages.',
        ),
        DeclareLaunchArgument(
            'database_path',
            default_value=os.path.expanduser(
                '~/.ros/apache_test_2_fast_camera_imu.db'
            ),
            description='RTAB-Map database path.',
        ),
        DeclareLaunchArgument(
            'rtabmap_viz',
            default_value='true',
            description='Launch the RTAB-Map visualizer.',
        ),
        rgbd_sync,
        imu_filter,
        rgbd_odometry,
        rtabmap,
        rtabmap_viz,
        ExecuteProcess(
            condition=IfCondition(play_bag),
            cmd=[
                'ros2', 'bag', 'play', mcap_path,
                '--storage', storage_id,
                '--clock',
                '--start-offset', start_offset,
                '--rate', bag_rate,
                '--topics',
                rgb_topic, depth_topic, camera_info_topic, imu_topic, tf_static_topic,
            ],
            output='screen',
        ),
    ])
