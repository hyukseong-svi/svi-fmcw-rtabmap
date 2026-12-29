#!/usr/bin/env python3
# FMCW UPDATES

# FMCW UPDATES
# Supports ICP odometry or the world -> fmcw_lidar transforms recorded in the bag.

import os

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, ExecuteProcess
from launch.conditions import IfCondition, UnlessCondition
from launch.substitutions import LaunchConfiguration, PathJoinSubstitution, PythonExpression
from launch_ros.actions import Node
from launch_ros.parameter_descriptions import ParameterValue
from launch_ros.substitutions import FindPackageShare


def generate_launch_description():
    bag_profile = LaunchConfiguration('bag_profile')
    mcap_path = LaunchConfiguration('mcap_path')
    storage_id = LaunchConfiguration('storage_id')
    play_bag = LaunchConfiguration('play_bag')
    bag_rate = LaunchConfiguration('bag_rate')
    start_offset = LaunchConfiguration('start_offset')
    use_sim_time = LaunchConfiguration('use_sim_time')
    lidar_topic = LaunchConfiguration('lidar_topic')
    imu_topic = LaunchConfiguration('imu_topic')
    filtered_imu_topic = LaunchConfiguration('filtered_imu_topic')
    rgb_topic = LaunchConfiguration('rgb_topic')
    depth_topic = LaunchConfiguration('depth_topic')
    camera_info_topic = LaunchConfiguration('camera_info_topic')
    tf_topic = LaunchConfiguration('tf_topic')
    tf_static_topic = LaunchConfiguration('tf_static_topic')
    clock_topic = LaunchConfiguration('clock_topic')
    frame_id = LaunchConfiguration('frame_id')
    icp_frame_id = LaunchConfiguration('icp_frame_id')
    odom_frame_id = LaunchConfiguration('odom_frame_id')
    odom_topic = LaunchConfiguration('odom_topic')
    use_icp = LaunchConfiguration('use_icp')
    detection_rate = LaunchConfiguration('detection_rate')
    database_path = LaunchConfiguration('database_path')

    mcap_path_default = PythonExpression([
        "'",
# FMCW UPDATES
        os.path.expanduser('~/Documents/Test_1222_FMCW_10Scans_0.mcap'),
        "' if '",
        bag_profile,
        "' == '10scans' else '",
        os.path.expanduser('~/Documents/Test_1222_FMCW_Continuous_0.mcap'),
        "'",
    ])
    database_path_default = PythonExpression([
        "'",
# FMCW UPDATES
        os.path.expanduser('~/.ros/Test_1222_FMCW_10Scans_ICP_mapping.db'),
        "' if '",
        bag_profile,
        "' == '10scans' and '",
        use_icp,
        "' == 'true' else '",
# FMCW UPDATES
        os.path.expanduser('~/.ros/Test_1222_FMCW_10Scans_TF_mapping.db'),
        "' if '",
        bag_profile,
        "' == '10scans' else '",
        os.path.expanduser('~/.ros/Test_1222_FMCW_Continuous_ICP_mapping.db'),
        "' if '",
        use_icp,
        "' == 'true' else '",
        os.path.expanduser('~/.ros/Test_1222_FMCW_Continuous_TF_mapping.db'),
        "'",
    ])

    fmcw_parameters = {
        'Icp/FMCWVelocityWeight': '2.0',
        'Icp/FMCWVelocitySigma': '0.1',
        'Icp/FMCWPolarizationWeight': '0.25',
        'Icp/FMCWPolarizationSigma': '0.2',
    }

    camera_remappings = [
        ('rgb/image', rgb_topic),
        ('rgb/camera_info', camera_info_topic),
        ('depth/image', depth_topic),
    ]
    tf_remappings = [('scan_cloud', lidar_topic)] + camera_remappings
    icp_remappings = [
        ('scan_cloud', '/icp_odometry/odom_deskewed_input_scan'),
    ] + camera_remappings

    lidar_mount_tf = Node(
        condition=IfCondition(use_icp),
        package='tf2_ros',
        executable='static_transform_publisher',
        name='lidar_mount_tf',
        output='screen',
        arguments=[
            '--x', LaunchConfiguration('lidar_mount_x'),
            '--y', LaunchConfiguration('lidar_mount_y'),
            '--z', LaunchConfiguration('lidar_mount_z'),
            '--roll', LaunchConfiguration('lidar_mount_roll'),
            '--pitch', LaunchConfiguration('lidar_mount_pitch'),
            '--yaw', LaunchConfiguration('lidar_mount_yaw'),
# FMCW UPDATES
            '--frame-id', icp_frame_id,
            '--child-frame-id', 'fmcw_lidar',
        ],
        parameters=[{'use_sim_time': use_sim_time}],
    )

    imu_filter = Node(
        condition=IfCondition(use_icp),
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
                'qos_overrides./drone1/sensors/imu.subscription.reliability': 'best_effort',
            },
        ],
        remappings=[
            ('imu/data_raw', imu_topic),
            ('imu/data', filtered_imu_topic),
        ],
    )

    icp_odometry = Node(
        condition=IfCondition(use_icp),
        package='rtabmap_odom',
        executable='icp_odometry',
        name='icp_odometry',
        output='screen',
        parameters=[
            {
                'use_sim_time': use_sim_time,
                'frame_id': icp_frame_id,
                'odom_frame_id': odom_frame_id,
                'qos': 2,
                'qos_imu': 2,
                'subscribe_imu': True,
                'subscribe_scan_cloud': True,
                'approx_sync': True,
                'queue_size': 30,
                'wait_for_transform': 0.2,
                'Reg/Force3DoF': 'false',
                'wait_imu_to_init': True,
                'imu_queue_size': 1000,
                'publish_tf': True,
                'deskewing': True,
                'deskewing_imu': True,
                'scan_voxel_size': 0.1,
                'Icp/PointToPlane': 'true',
                'Icp/Iterations': '30',
                'Icp/MaxCorrespondenceDistance': '8.0',
                'Icp/MaxTranslation': '8.0',
                'Odom/Strategy': '0',
                'Odom/GuessSmoothingDelay': '0.5',
# FMCW UPDATES
            },
            fmcw_parameters,
        ],
        remappings=[
            ('scan_cloud', lidar_topic),
            ('imu', filtered_imu_topic),
            ('odom', odom_topic),
        ],
    )

    rtabmap_tf = Node(
        condition=UnlessCondition(use_icp),
        package='rtabmap_slam',
        executable='rtabmap',
        name='rtabmap',
        output='screen',
        parameters=[
            {
                'use_sim_time': use_sim_time,
                'frame_id': frame_id,
                'odom_frame_id': odom_frame_id,
                'map_frame_id': 'map',
                'database_path': database_path,
                'qos': 2,
                'qos_image': 2,
                'qos_camera_info': 2,
                'qos_scan': 2,
                'qos_odom': 2,
                'subscribe_odom': False,
                'subscribe_scan_cloud': True,
                'subscribe_scan': False,
                'subscribe_rgb': True,
                'subscribe_depth': True,
                'subscribe_imu': False,
                'approx_sync': True,
                'approx_sync_max_interval': 0.5,
                'wait_for_transform': 0.2,
                'Rtabmap/DetectionRate': ParameterValue(detection_rate, value_type=str),
                'RGBD/Enabled': 'true',
                'RGBD/LinearUpdate': '0.05',
                'RGBD/AngularUpdate': '0.05',
                'RGBD/NeighborLinkRefining': 'false',
                'RGBD/ProximityBySpace': 'false',
                'RGBD/ProximityPathMaxNeighbors': '0',
                'Reg/Strategy': '2',
                'Grid/Sensor': '0',
                'Grid/3D': 'true',
                'Grid/CellSize': '0.1',
                'Grid/RangeMax': '35.0',
                'Mem/IncrementalMemory': 'true',
# FMCW UPDATES
            },
            fmcw_parameters,
        ],
        remappings=tf_remappings,
    )

    rtabmap_icp = Node(
        condition=IfCondition(use_icp),
        package='rtabmap_slam',
        executable='rtabmap',
        name='rtabmap',
        output='screen',
        parameters=[
            {
                'use_sim_time': use_sim_time,
                'frame_id': icp_frame_id,
                'database_path': database_path,
                'qos': 2,
                'qos_image': 2,
                'qos_camera_info': 2,
                'qos_scan': 2,
                'qos_odom': 2,
                'subscribe_odom': True,
                'subscribe_scan_cloud': True,
                'subscribe_scan': False,
                'subscribe_rgb': True,
                'subscribe_depth': True,
                'subscribe_imu': False,
                'approx_sync': True,
                'approx_sync_max_interval': 0.5,
                'wait_for_transform': 0.2,
                'Rtabmap/DetectionRate': ParameterValue(detection_rate, value_type=str),
                'RGBD/Enabled': 'true',
                'RGBD/LinearUpdate': '0.05',
                'RGBD/AngularUpdate': '0.05',
                'RGBD/NeighborLinkRefining': 'true',
                'RGBD/ProximityBySpace': 'true',
                'RGBD/ProximityPathMaxNeighbors': '1',
                'Reg/Strategy': '2',
                'Grid/Sensor': '0',
                'Grid/3D': 'true',
                'Grid/CellSize': '0.1',
                'Grid/RangeMax': '35.0',
                'Icp/MaxCorrespondenceDistance': '8.0',
                'Icp/MaxTranslation': '8.0',
                'Mem/IncrementalMemory': 'true',
# FMCW UPDATES
            },
            fmcw_parameters,
        ],
        remappings=icp_remappings + [('odom', odom_topic)],
    )

    rtabmap_viz_tf = Node(
        condition=IfCondition(PythonExpression([
            "'", use_icp, "' == 'false' and '",
            LaunchConfiguration('rtabmap_viz'), "' == 'true'",
        ])),
        package='rtabmap_viz',
        executable='rtabmap_viz',
        name='rtabmap_viz',
        output='screen',
        parameters=[
            {
                'use_sim_time': use_sim_time,
                'frame_id': frame_id,
                'odom_frame_id': odom_frame_id,
                'qos': 2,
                'qos_image': 2,
                'qos_camera_info': 2,
                'qos_scan': 2,
                'qos_odom': 2,
                'subscribe_rgb': True,
                'subscribe_depth': True,
                'subscribe_scan_cloud': True,
                'subscribe_odom': False,
                'subscribe_imu': False,
                'approx_sync': True,
                'queue_size': 30,
            },
        ],
        remappings=tf_remappings,
    )

    rtabmap_viz_icp = Node(
        condition=IfCondition(PythonExpression([
            "'", use_icp, "' == 'true' and '",
            LaunchConfiguration('rtabmap_viz'), "' == 'true'",
        ])),
        package='rtabmap_viz',
        executable='rtabmap_viz',
        name='rtabmap_viz',
        output='screen',
        parameters=[
            {
                'use_sim_time': use_sim_time,
                'frame_id': icp_frame_id,
                'qos': 2,
                'qos_image': 2,
                'qos_camera_info': 2,
                'qos_scan': 2,
                'qos_odom': 2,
                'subscribe_scan_cloud': True,
                'subscribe_rgb': True,
                'subscribe_depth': True,
                'subscribe_odom': True,
                'subscribe_imu': False,
                'approx_sync': True,
                'queue_size': 30,
            },
        ],
        remappings=icp_remappings + [('odom', odom_topic)],
    )

    rviz = Node(
        condition=IfCondition(LaunchConfiguration('rviz')),
        package='rviz2',
        executable='rviz2',
        name='rviz2',
        output='screen',
        arguments=[
            '-d',
            PathJoinSubstitution([
                FindPackageShare('rtabmap_demos'),
# FMCW UPDATES
                'config',
                'isaac_fmcw_tf_mapping.rviz',
            ]),
        ],
        parameters=[{'use_sim_time': use_sim_time}],
    )

    play_mcap_icp = ExecuteProcess(
        condition=IfCondition(PythonExpression([
            "'", play_bag, "' == 'true' and '", use_icp, "' == 'true'",
        ])),
        cmd=[
            'ros2', 'bag', 'play', mcap_path,
            '--storage', storage_id,
            '--start-offset', start_offset,
            '--rate', bag_rate,
            '--disable-keyboard-controls',
            '--topics',
            lidar_topic, rgb_topic, depth_topic, camera_info_topic,
            imu_topic, tf_static_topic, clock_topic,
        ],
        output='screen',
    )

    play_mcap_tf = ExecuteProcess(
        condition=IfCondition(PythonExpression([
            "'", play_bag, "' == 'true' and '", use_icp, "' == 'false'",
        ])),
        cmd=[
            'ros2', 'bag', 'play', mcap_path,
            '--storage', storage_id,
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
        DeclareLaunchArgument(
            'bag_profile',
            default_value='continuous',
            description='Select the built-in 10scans or continuous MCAP profile.',
            choices=['10scans', 'continuous'],
        ),
        DeclareLaunchArgument(
            'mcap_path',
            default_value=mcap_path_default,
            description='Override the path selected by bag_profile.',
        ),
        DeclareLaunchArgument(
            'storage_id',
            default_value='mcap',
            description='ROS 2 bag storage plugin.',
        ),
        DeclareLaunchArgument(
            'play_bag',
            default_value='true',
            description='Play the MCAP automatically.',
        ),
        DeclareLaunchArgument(
            'bag_rate',
            default_value='5.0',
            description='MCAP storage playback rate.',
        ),
        DeclareLaunchArgument(
            'start_offset',
            default_value='0.0',
            description='Keep at 0.0 to replay one-shot /tf_static transforms from the start.',
        ),
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
            description='Use the recorded /clock topic.',
        ),
        DeclareLaunchArgument(
# FMCW UPDATES
            'lidar_topic',
            default_value='/fmcw/points',
            description='FMCW LiDAR PointCloud2 topic recorded in the bag.',
        ),
        DeclareLaunchArgument(
            'imu_topic',
            default_value='/drone1/sensors/imu',
            description='Raw IMU topic used for ICP odometry and deskewing.',
        ),
        DeclareLaunchArgument(
            'filtered_imu_topic',
            default_value='/imu/data_filtered',
            description='Orientation-filtered IMU topic used by ICP odometry.',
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
            'tf_topic',
            default_value='/tf',
            description='Dynamic TF topic to replay from the bag.',
        ),
        DeclareLaunchArgument(
            'tf_static_topic',
            default_value='/tf_static',
            description='Static transforms recorded in the bag.',
        ),
        DeclareLaunchArgument(
            'clock_topic',
            default_value='/clock',
            description='Recorded simulation clock topic.',
        ),
        DeclareLaunchArgument(
# FMCW UPDATES
            'frame_id',
            default_value='fmcw_lidar',
            description='Point-cloud frame used by recorded-TF mapping.',
        ),
        DeclareLaunchArgument(
            'icp_frame_id',
            default_value='drone_base_link',
            description='Body frame used by ICP odometry; the LiDAR mount is published relative to it.',
        ),
        DeclareLaunchArgument(
            'odom_frame_id',
            default_value='world',
            description='Parent frame of the LiDAR in the bag TF tree and the ICP odometry frame.',
        ),
        DeclareLaunchArgument(
            'odom_topic',
            default_value='/icp_odometry/odom',
            description='Odometry topic used when ICP odometry is enabled.',
        ),
        DeclareLaunchArgument(
            'use_icp',
            default_value='false',
            description='Use sensor-derived ICP/IMU odometry; false uses recorded TF as a reference trajectory.',
        ),
        DeclareLaunchArgument(
            'lidar_mount_x',
# FMCW UPDATES
            default_value='0.2',
            description='Measured FMCW LiDAR x offset from the ICP body frame, in meters.',
        ),
        DeclareLaunchArgument(
            'lidar_mount_y',
# FMCW UPDATES
            default_value='0.0',
            description='Measured FMCW LiDAR y offset from the ICP body frame, in meters.',
        ),
        DeclareLaunchArgument(
            'lidar_mount_z',
# FMCW UPDATES
            default_value='0.0',
            description='Measured FMCW LiDAR z offset from the ICP body frame, in meters.',
        ),
        DeclareLaunchArgument(
            'lidar_mount_roll',
# FMCW UPDATES
            default_value='0.0',
            description='FMCW LiDAR roll relative to the ICP body frame, in radians.',
        ),
        DeclareLaunchArgument(
            'lidar_mount_pitch',
# FMCW UPDATES
            default_value='0.0',
            description='FMCW LiDAR pitch relative to the ICP body frame, in radians.',
        ),
        DeclareLaunchArgument(
            'lidar_mount_yaw',
# FMCW UPDATES
            default_value='0.0',
            description='FMCW LiDAR yaw relative to the ICP body frame, in radians.',
        ),
        DeclareLaunchArgument(
            'detection_rate',
            default_value='2',
            description='Maximum RTAB-Map update rate in Hz; use 0 to process every cloud.',
        ),
        DeclareLaunchArgument(
            'database_path',
            default_value=database_path_default,
            description='Override the per-profile RTAB-Map database path.',
        ),
        DeclareLaunchArgument(
            'rtabmap_viz',
            default_value='true',
            description='Launch the RTAB-Map visualizer.',
        ),
        DeclareLaunchArgument(
            'rviz',
            default_value='true',
            description='Launch RViz with the accumulated RTAB-Map cloud display.',
        ),
        lidar_mount_tf,
        imu_filter,
        icp_odometry,
        rtabmap_tf,
        rtabmap_icp,
        rtabmap_viz_tf,
        rtabmap_viz_icp,
        rviz,
        play_mcap_icp,
        play_mcap_tf,
    ])
