#!/usr/bin/env python3
# FMCW UPDATES

import os

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, ExecuteProcess
from launch.conditions import IfCondition
from launch.substitutions import LaunchConfiguration, PathJoinSubstitution
from launch_ros.actions import Node
from launch_ros.substitutions import FindPackageShare


def generate_launch_description():
    mcap_path = LaunchConfiguration('mcap_path')
    play_bag = LaunchConfiguration('play_bag')
    bag_rate = LaunchConfiguration('bag_rate')
    start_offset = LaunchConfiguration('start_offset')
    use_sim_time = LaunchConfiguration('use_sim_time')
    rgb_topic = LaunchConfiguration('rgb_topic')
    depth_topic = LaunchConfiguration('depth_topic')
    camera_info_topic = LaunchConfiguration('camera_info_topic')
    lidar_topic = LaunchConfiguration('lidar_topic')
    imu_topic = LaunchConfiguration('imu_topic')
    tf_static_topic = LaunchConfiguration('tf_static_topic')
    clock_topic = LaunchConfiguration('clock_topic')
    rgbd_topic = LaunchConfiguration('rgbd_topic')
    base_frame_id = LaunchConfiguration('base_frame_id')
    odom_frame_id = LaunchConfiguration('odom_frame_id')
    map_frame_id = LaunchConfiguration('map_frame_id')
    odom_topic = LaunchConfiguration('odom_topic')
    database_path = LaunchConfiguration('database_path')

    rgbd_sync = Node(
        package='rtabmap_sync',
        executable='rgbd_sync',
        name='rgbd_sync',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'approx_sync': True,
            'approx_sync_max_interval': 1.0,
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
            'qos_overrides./drone1/sensors/imu.subscription.reliability': 'best_effort',
        }],
        remappings=[
            ('imu/data_raw', imu_topic),
            ('imu/data', '/imu/data_filtered'),
        ],
    )

    rgbd_odometry = Node(
        package='rtabmap_odom',
        executable='rgbd_odometry',
        name='rgbd_odometry',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'frame_id': base_frame_id,
            'odom_frame_id': odom_frame_id,
            'subscribe_rgbd': True,
            'subscribe_imu': True,
            'wait_imu_to_init': True,
            'approx_sync': True,
            'approx_sync_max_interval': 0.5,
            'queue_size': 100,
            'wait_for_transform': 0.5,
            'qos': 2,
            'qos_imu': 2,
            'publish_tf': True,
            'Odom/Strategy': '0',
            'Reg/Force3DoF': 'false',
        }],
        remappings=[
            ('rgbd_image', rgbd_topic),
            ('imu', '/imu/data_filtered'),
            ('odom', odom_topic),
        ],
    )

    # Keep visual-inertial odometry independent from the sparse LiDAR stream.
    mapping_parameters = {
        'use_sim_time': use_sim_time,
        'frame_id': base_frame_id,
        'odom_frame_id': '',
        'map_frame_id': map_frame_id,
        'database_path': database_path,
        'subscribe_odom': True,
        'subscribe_scan_cloud': True,
        'subscribe_rgbd': False,
        'subscribe_rgb': False,
        'subscribe_depth': False,
        'subscribe_scan': False,
        'subscribe_imu': False,
        'approx_sync': True,
        'approx_sync_max_interval': 2.0,
        'queue_size': 100,
        'sync_queue_size': 100,
        'wait_for_transform': 0.5,
        'qos': 2,
        'qos_scan': 2,
        'qos_odom': 2,
        'Rtabmap/DetectionRate': '0',
        'Mem/IncrementalMemory': 'true',
        'Reg/Strategy': '1',
        'Reg/Force3DoF': 'false',
        'RGBD/ProximityPathMaxNeighbors': '0',
        'Icp/VoxelSize': '0.1',
        'Icp/MaxCorrespondenceDistance': '8.0',
        'Icp/MaxTranslation': '8.0',
# FMCW UPDATES
        'Icp/FMCWVelocityWeight': '2.0',
        'Icp/FMCWVelocitySigma': '0.1',
        'Icp/FMCWPolarizationWeight': '0.25',
        'Icp/FMCWPolarizationSigma': '0.2',
        'Grid/Sensor': '0',
        'Grid/3D': 'true',
        'Grid/RayTracing': 'true',
        'Grid/CellSize': '0.1',
        'Grid/RangeMax': '35.0',
    }

    rtabmap = Node(
        package='rtabmap_slam',
        executable='rtabmap',
        name='rtabmap',
        output='screen',
        arguments=['--delete_db_on_start'],
        parameters=[mapping_parameters],
        remappings=[
            ('scan_cloud', lidar_topic),
            ('odom', odom_topic),
        ],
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
            ('cloud_map', '/rtabmap/cloud_map'),
        ],
    )

    rtabmap_viz = Node(
        condition=IfCondition(LaunchConfiguration('rtabmap_viz')),
        package='rtabmap_viz',
        executable='rtabmap_viz',
        name='rtabmap_viz',
        output='screen',
        parameters=[{
            'use_sim_time': use_sim_time,
            'frame_id': base_frame_id,
            'odom_frame_id': odom_frame_id,
            'subscribe_odom': True,
            'subscribe_odom_info': True,
            'subscribe_scan_cloud': True,
            'subscribe_rgbd': False,
            'subscribe_rgb': False,
            'subscribe_depth': False,
            'subscribe_imu': False,
            'approx_sync': True,
            'approx_sync_max_interval': 0.5,
            'queue_size': 100,
            'qos': 2,
            'qos_scan': 2,
            'qos_odom': 2,
        }],
        remappings=[
            ('scan_cloud', lidar_topic),
            ('odom', odom_topic),
        ],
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
                'config',
                'isaac_fmcw_tf_mapping.rviz',
            ]),
# FMCW UPDATES
        ],
        parameters=[{'use_sim_time': use_sim_time}],
    )

    # Replay recorded /clock and static extrinsics, but not dynamic /tf: odometry
    # publishes the live odom-to-base transform for the mapping pipeline.
    play_mcap = ExecuteProcess(
        condition=IfCondition(play_bag),
        cmd=[
            'ros2', 'bag', 'play', mcap_path,
            '--storage', 'mcap',
            '--start-offset', start_offset,
            '--rate', bag_rate,
            '--disable-keyboard-controls',
            '--topics',
            rgb_topic, depth_topic, camera_info_topic, lidar_topic,
            imu_topic, tf_static_topic, clock_topic,
        ],
        output='screen',
    )

    return LaunchDescription([
        DeclareLaunchArgument(
            'mcap_path',
            default_value=os.path.expanduser(
                '~/Documents/1223_FMCW_WaterTower_Snapshot_10Scans_0.mcap'
            ),
# FMCW UPDATES
            description='Water Tower snapshot FMCW LiDAR, RGB-D camera, IMU, TF-static, and clock MCAP.',
        ),
        DeclareLaunchArgument(
            'play_bag',
            default_value='true',
            description='Play the selected MCAP topics automatically.',
        ),
        DeclareLaunchArgument(
            'bag_rate',
            default_value='1.0',
            description='Playback rate; slower playback can help on slower computers.',
        ),
        DeclareLaunchArgument(
            'start_offset',
            default_value='0.0',
            description='Bag start offset; keep at 0.0 to replay the one-shot /tf_static data.',
        ),
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
            description='Use the recorded /clock topic so sensor timestamps stay aligned.',
        ),
        DeclareLaunchArgument(
            'rgb_topic',
            default_value='/drone1/camera/color/image_raw',
            description='RGB camera image topic.',
        ),
        DeclareLaunchArgument(
            'depth_topic',
            default_value='/drone1/camera/depth',
            description='Depth image topic registered to the RGB camera.',
        ),
        DeclareLaunchArgument(
            'camera_info_topic',
            default_value='/drone1/camera/color/camera_info',
            description='RGB camera calibration topic.',
        ),
# FMCW UPDATES
        DeclareLaunchArgument(
            'lidar_topic',
            default_value='/fmcw/points',
            description='Sparse FMCW LiDAR PointCloud2 topic.',
        ),
        DeclareLaunchArgument(
            'imu_topic',
            default_value='/drone1/sensors/imu',
            description='Raw IMU topic with a recorded static transform to the base frame.',
        ),
        DeclareLaunchArgument(
            'tf_static_topic',
            default_value='/tf_static',
            description='Recorded static camera, LiDAR, and IMU transforms.',
        ),
        DeclareLaunchArgument(
            'clock_topic',
            default_value='/clock',
            description='Recorded simulation clock topic; replayed instead of generating another clock.',
        ),
        DeclareLaunchArgument(
            'rgbd_topic',
            default_value='/camera/rgbd_image',
            description='Synchronized camera stream used for visual-inertial odometry.',
        ),
        DeclareLaunchArgument(
            'base_frame_id',
            default_value='drone_base_link',
            description='Robot frame used by visual-inertial odometry and LiDAR mapping.',
        ),
        DeclareLaunchArgument(
            'odom_frame_id',
            default_value='odom',
            description='Odometry frame generated from the camera and IMU.',
        ),
        DeclareLaunchArgument(
            'map_frame_id',
            default_value='map',
            description='RTAB-Map map frame.',
        ),
        DeclareLaunchArgument(
            'odom_topic',
# FMCW UPDATES
            default_value='/rgbd_odometry/odom',
            description='Camera/IMU odometry paired with each sparse FMCW scan.',
        ),
        DeclareLaunchArgument(
            'database_path',
# FMCW UPDATES
            default_value=os.path.expanduser(
                '~/.ros/1223_FMCW_WaterTower_Snapshot_10Scans_0.db'
            ),
            description='RTAB-Map database path; the launch starts a fresh database.',
        ),
        DeclareLaunchArgument(
            'rtabmap_viz',
            default_value='false',
            description='Launch the RTAB-Map visualization window.',
        ),
        DeclareLaunchArgument(
            'rviz',
            default_value='true',
            description='Launch RViz with the accumulated 3D point-cloud map.',
        ),
        rgbd_sync,
        imu_filter,
        rgbd_odometry,
        rtabmap,
        map_assembler,
        rtabmap_viz,
        rviz,
        play_mcap,
    ])
