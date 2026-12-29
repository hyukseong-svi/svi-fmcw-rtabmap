#!/usr/bin/env python3

import os

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, IncludeLaunchDescription
from launch.launch_description_sources import PythonLaunchDescriptionSource
from launch.substitutions import LaunchConfiguration, PathJoinSubstitution
from launch_ros.substitutions import FindPackageShare


def generate_launch_description():
    tof_camera_launch = PythonLaunchDescriptionSource(
        PathJoinSubstitution([
            FindPackageShare('rtabmap_demos'),
            'launch',
            'isaac',
            'isaac_sim_drone_demo_tof_lidar_camera_tf.launch.py',
        ])
    )

    forwarded_arguments = {
        'use_sim_time': LaunchConfiguration('use_sim_time'),
        'mcap_path': LaunchConfiguration('mcap_path'),
        'play_bag': LaunchConfiguration('play_bag'),
        'bag_rate': LaunchConfiguration('bag_rate'),
        'sensor_idle_timeout': LaunchConfiguration('sensor_idle_timeout'),
        'final_cloud_topic': LaunchConfiguration('final_cloud_topic'),
        'field_cloud_topic': LaunchConfiguration('field_cloud_topic'),
        'field_cloud_frame_id': LaunchConfiguration('field_cloud_frame_id'),
        'field_cloud_max_scans': LaunchConfiguration('field_cloud_max_scans'),
        'final_cloud_path': LaunchConfiguration('final_cloud_path'),
        'database_path': LaunchConfiguration('database_path'),
        'frame_id': LaunchConfiguration('frame_id'),
        'odom_frame_id': LaunchConfiguration('odom_frame_id'),
        'map_frame_id': LaunchConfiguration('map_frame_id'),
        'fmcw_velocity_weight': LaunchConfiguration('fmcw_velocity_weight'),
        'fmcw_velocity_sigma': LaunchConfiguration('fmcw_velocity_sigma'),
        'fmcw_polarization_weight': LaunchConfiguration('fmcw_polarization_weight'),
        'fmcw_polarization_sigma': LaunchConfiguration('fmcw_polarization_sigma'),
        'rgb_topic': LaunchConfiguration('rgb_topic'),
        'depth_topic': LaunchConfiguration('depth_topic'),
        'camera_info_topic': LaunchConfiguration('camera_info_topic'),
        'lidar_topic': LaunchConfiguration('lidar_topic'),
        'imu_topic': LaunchConfiguration('imu_topic'),
        'tf_topic': LaunchConfiguration('tf_topic'),
        'tf_static_topic': LaunchConfiguration('tf_static_topic'),
        'clock_topic': LaunchConfiguration('clock_topic'),
        'rtabmap_viz': LaunchConfiguration('rtabmap_viz'),
        'rviz': LaunchConfiguration('rviz'),
    }

    return LaunchDescription([
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
            description='Use the recorded /clock topic.',
        ),
        DeclareLaunchArgument(
            'mcap_path',
            default_value=os.path.expanduser(
                '~/Documents/Test_1222_FMCW_Continuous_0.mcap'
            ),
            description='FMCW continuous-mode MCAP path.',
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
            'sensor_idle_timeout',
            default_value='10.0',
            description='Save the assembled field cloud after sensor input stops.',
        ),
        DeclareLaunchArgument(
            'final_cloud_topic',
            default_value='/final_cloud_map',
            description='RTAB-Map geometry-only occupancy cloud topic.',
        ),
        DeclareLaunchArgument(
            'field_cloud_topic',
            default_value='/field_cloud_map',
            description='Full-resolution assembled FMCW cloud topic.',
        ),
        DeclareLaunchArgument(
            'field_cloud_frame_id',
            default_value='rtabmap_map',
            description='Fixed frame for the full-resolution field-preserving cloud.',
        ),
        DeclareLaunchArgument(
            'field_cloud_max_scans',
            default_value='1000',
            description='Maximum sensor scans retained in the assembled cloud.',
        ),
        DeclareLaunchArgument(
            'final_cloud_path',
            default_value=os.path.expanduser(
                '~/Documents/Test_1222_FMCW_Continuous_0_final_point_cloud.pcd'
            ),
            description='Output path for the full-field binary PCD.',
        ),
        DeclareLaunchArgument(
            'database_path',
            default_value=os.path.expanduser(
                '~/.ros/Test_1222_FMCW_Continuous_0.db'
            ),
            description='RTAB-Map database path.',
        ),
        DeclareLaunchArgument(
            'frame_id',
            default_value='fmcw_lidar',
            description='FMCW point-cloud frame recorded in the bag.',
        ),
        DeclareLaunchArgument(
            'odom_frame_id',
            default_value='world',
            description='Parent frame of the recorded world-to-LiDAR trajectory.',
        ),
        DeclareLaunchArgument(
            'map_frame_id',
            default_value='rtabmap_map',
            description='RTAB-Map map frame.',
        ),
        DeclareLaunchArgument(
            'fmcw_velocity_weight',
            default_value='2.0',
            description='FMCW radial-velocity ICP weight.',
        ),
        DeclareLaunchArgument(
            'fmcw_velocity_sigma',
            default_value='0.1',
            description='FMCW radial-velocity ICP sigma.',
        ),
        DeclareLaunchArgument(
            'fmcw_polarization_weight',
            default_value='0.25',
            description='FMCW polarization ICP weight.',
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
            description='Depth camera image topic.',
        ),
        DeclareLaunchArgument(
            'camera_info_topic',
            default_value='/drone1/camera/color/camera_info',
            description='RGB camera calibration topic.',
        ),
        DeclareLaunchArgument(
            'lidar_topic',
            default_value='/fmcw/points',
            description='FMCW LiDAR PointCloud2 topic recorded in the bag.',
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
            'rtabmap_viz',
            default_value='true',
            description='Launch the RTAB-Map visualization window.',
        ),
        DeclareLaunchArgument(
            'rviz',
            default_value='true',
            description='Launch RViz.',
        ),
        IncludeLaunchDescription(
            tof_camera_launch,
            launch_arguments=forwarded_arguments.items(),
        ),
    ])
