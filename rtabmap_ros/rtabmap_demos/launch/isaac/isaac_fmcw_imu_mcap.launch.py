#!/usr/bin/env python3
# FMCW UPDATES

# FMCW UPDATES
# This launch uses only FMCW LiDAR and IMU data from the mixed-topic bag.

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
    imu_topic = LaunchConfiguration('imu_topic')
    filtered_imu_topic = LaunchConfiguration('filtered_imu_topic')
    tf_topic = LaunchConfiguration('tf_topic')
    tf_static_topic = LaunchConfiguration('tf_static_topic')
    frame_id = LaunchConfiguration('frame_id')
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
        'approx_sync_max_interval': 1.0,
        'queue_size': 30,
        'wait_for_transform': 0.2,
        'Reg/Force3DoF': 'false',
    }

    odometry_remappings = [
        ('scan_cloud', lidar_topic),
        ('imu', filtered_imu_topic),
    ]
    slam_remappings = odometry_remappings

    imu_mount_tf = Node(
        condition=IfCondition(LaunchConfiguration('publish_imu_tf')),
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
                'publish_tf': True,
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
                'database_path': database_path,
                'subscribe_odom': True,
                'subscribe_rgb': False,
                'subscribe_depth': False,
                'subscribe_scan_cloud': True,
                'subscribe_imu': True,
                'approx_sync': True,
                'approx_sync_max_interval': 1.0,
                'Reg/Strategy': '1',
                'Grid/Sensor': '0',
                'Grid/3D': 'true',
                'RGBD/Enabled': 'false',
                'RGBD/NeighborLinkRefining': 'true',
                'RGBD/ProximityBySpace': 'true',
            },
        ],
        remappings=slam_remappings + [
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
                'odom_frame_id': odom_frame_id,
                'subscribe_rgb': False,
                'subscribe_depth': False,
                'subscribe_scan_cloud': True,
                'subscribe_imu': True,
                'approx_sync': True,
                'approx_sync_max_interval': 1.0,
                'queue_size': 30,
            },
            {
                'subscribe_odom': True,
                'subscribe_odom_info': True,
            },
        ],
        remappings=slam_remappings + [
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
            '--topics', lidar_topic, imu_topic, tf_topic, tf_static_topic,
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
            description='Path to the Isaac Sim ROS 2 MCAP bag with FMCW LiDAR and IMU.',
        ),
        DeclareLaunchArgument(
            'storage_id',
            default_value='mcap',
            description='ROS 2 bag storage plugin (for example, mcap or sqlite3).',
        ),
        DeclareLaunchArgument(
            'play_bag',
            default_value='true',
            description='Play the MCAP automatically.',
        ),
        DeclareLaunchArgument(
            'bag_rate',
            default_value='0.5',
            description='MCAP playback rate; slower playback gives the ICP pipeline time to process each of the four scans.',
        ),
        DeclareLaunchArgument(
            'start_offset',
            default_value='23.5',
            description='Start before the first LiDAR scan (around 24.05 s); set to 0.0 to replay from the beginning.',
        ),
        DeclareLaunchArgument(
            'clock_frequency',
            default_value='250',
            description='Frequency in Hz for the generated /clock topic.',
        ),
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
            description='Use the /clock published during MCAP playback.',
        ),
        DeclareLaunchArgument(
# FMCW UPDATES
            'lidar_topic',
            default_value='/fmcw/points',
            description='FMCW LiDAR PointCloud2 topic.',
        ),
        DeclareLaunchArgument(
            'imu_topic',
            default_value='/imu',
            description='Raw IMU topic from the bag, input to the orientation filter.',
        ),
        DeclareLaunchArgument(
            'filtered_imu_topic',
            default_value='/imu/data_filtered',
            description='Filtered IMU topic used by ICP odometry and RTAB-Map.',
        ),
        DeclareLaunchArgument(
            'tf_topic',
            default_value='/tf',
            description='Dynamic TF topic to replay from the bag.',
        ),
        DeclareLaunchArgument(
            'tf_static_topic',
            default_value='/tf_static',
            description='Static TF topic to replay from the bag, if present.',
        ),
        DeclareLaunchArgument(
# FMCW UPDATES
            'frame_id',
            default_value='fmcw_lidar',
            description='Sensor frame recorded in the bag.',
        ),
        DeclareLaunchArgument(
            'imu_frame_id',
            default_value='base_link',
            description='Frame ID in the bag IMU messages.',
        ),
        DeclareLaunchArgument(
            'publish_imu_tf',
            default_value='true',
            description='Publish the static transform between the LiDAR and IMU frames.',
        ),
        DeclareLaunchArgument(
            'imu_tf_x',
            default_value='0.0',
            description='IMU-frame x offset from the LiDAR frame, in meters.',
        ),
        DeclareLaunchArgument(
            'imu_tf_y',
            default_value='0.0',
            description='IMU-frame y offset from the LiDAR frame, in meters.',
        ),
        DeclareLaunchArgument(
            'imu_tf_z',
            default_value='0.0',
            description='IMU-frame z offset from the LiDAR frame, in meters.',
        ),
        DeclareLaunchArgument(
            'imu_tf_roll',
            default_value='0.0',
            description='IMU-frame roll relative to the LiDAR frame, in radians.',
        ),
        DeclareLaunchArgument(
            'imu_tf_pitch',
            default_value='0.0',
            description='IMU-frame pitch relative to the LiDAR frame, in radians.',
        ),
        DeclareLaunchArgument(
            'imu_tf_yaw',
            default_value='0.0',
            description='IMU-frame yaw relative to the LiDAR frame, in radians.',
        ),
        DeclareLaunchArgument(
            'odom_frame_id',
            default_value='world',
            description='Odometry frame recorded as the parent of the LiDAR frame in this bag.',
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
        imu_mount_tf,
        imu_filter,
        icp_odometry,
        rtabmap,
        rtabmap_viz,
        play_mcap,
    ])
