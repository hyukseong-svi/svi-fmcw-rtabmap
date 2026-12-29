#!/usr/bin/env python3
# FMCW UPDATES

import os

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument
from launch.conditions import IfCondition
from launch.substitutions import LaunchConfiguration

from launch_ros.actions import Node

from ament_index_python.packages import (
    get_package_share_directory
)


def generate_launch_description():

    # ==========================================================
    # Launch arguments
    # ==========================================================

    use_sim_time = LaunchConfiguration("use_sim_time")
    use_deskewing = LaunchConfiguration("use_deskewing")
    use_rviz = LaunchConfiguration("use_rviz")

    lidar_topic = LaunchConfiguration("lidar_topic")
    imu_topic = LaunchConfiguration("imu_topic")

    frame_id = LaunchConfiguration("frame_id")
    fixed_frame_id = LaunchConfiguration("fixed_frame_id")

    database_path = LaunchConfiguration("database_path")

    # ==========================================================
    # 1. LiDAR deskewing
    #
    # Uses recorded TF:
    #
# FMCW UPDATES
    # world -> fmcw_lidar
    #
    # Input:
    #   /fmcw/points
    #
    # Output:
    #   /fmcw/points/deskewed
    #
    # IMPORTANT:
    # PointCloud2 must contain per-point timestamps.
    # ==========================================================

    lidar_deskewing = Node(

        package="rtabmap_util",
        executable="lidar_deskewing",

        name="lidar_deskewing",

        output="screen",

        condition=IfCondition(use_deskewing),

        parameters=[{

            "use_sim_time": use_sim_time,

            "fixed_frame_id": fixed_frame_id,

            "wait_for_transform": 0.2,

            "slerp": True,

            "queue_size": 20,

        }],

        remappings=[
# FMCW UPDATES

            ("input_cloud", "/fmcw/points"),

        ],
    )

    # ==========================================================
    # 2. ICP odometry
    #
    # Input:
# FMCW UPDATES
    #   /fmcw/points/deskewed
    #   /imu
    #
    # Output:
    #   /odom
# FMCW UPDATES
    #   TF: odom -> fmcw_lidar
    #
    # Uses the deskewed point cloud.
    # ==========================================================

    icp_odometry = Node(

        package="rtabmap_odom",
        executable="icp_odometry",

        name="icp_odometry",

        output="screen",

        parameters=[{

            "use_sim_time": use_sim_time,

            # Coordinate frames
            "frame_id": frame_id,
            "odom_frame_id": "odom",

            "publish_tf": True,

            # IMU initialization
            "wait_imu_to_init": True,

            # TF handling
            "wait_for_transform": 0.2,

            # Point cloud filtering
            "scan_voxel_size": 0.10,
            "scan_normal_k": 10,

            # ICP configuration
            "Icp/PointToPlane": "true",
            "Icp/Iterations": "30",
            "Icp/MaxCorrespondenceDistance": "1.0",
            "Icp/CorrespondenceRatio": "0.1",

            # Allow full 6-DoF
            "Reg/Force3DoF": "false",

            # Odometry settings
            "Odom/Strategy": "0",
            "Odom/ResetCountdown": "0",

        }],

        remappings=[

            (
# FMCW UPDATES
                "scan_cloud",
                "/fmcw/points/deskewed"
            ),

            (
                "imu",
                "/imu"
            ),

            (
                "odom",
                "/odom"
            ),

        ],
    )

    # ==========================================================
    # 3. RTAB-Map SLAM
    #
    # Input:
    #   /odom
# FMCW UPDATES
    #   /fmcw/points/deskewed
    #
    # Output:
    #   /rtabmap/mapData
    #   /rtabmap/cloud_map
    #   /rtabmap/grid_map
    #
    # TF:
    #   map -> odom
    # ==========================================================

    rtabmap = Node(

        package="rtabmap_slam",
        executable="rtabmap",

        name="rtabmap",

        output="screen",

        parameters=[{

            "use_sim_time": use_sim_time,

            # Frames
            "frame_id": frame_id,
            "map_frame_id": "map",

            "odom_frame_id": "odom",

            "publish_tf": True,

            # LiDAR-only mapping
            "subscribe_scan_cloud": True,

            "subscribe_depth": False,
            "subscribe_rgb": False,

            # Odometry diagnostics
            "subscribe_odom_info": True,

            # TF timeout
            "wait_for_transform": 0.2,

            # ICP registration
            "Reg/Strategy": "1",

            "Reg/Force3DoF": "false",

            "Icp/PointToPlane": "true",
            "Icp/Iterations": "30",

            "Icp/MaxCorrespondenceDistance": "1.0",

            "Icp/CorrespondenceRatio": "0.1",

            "Icp/VoxelSize": "0.10",

            # Mapping
            "RGBD/NeighborLinkRefining": "true",

            "RGBD/ProximityBySpace": "true",

            "RGBD/ProximityByTime": "false",

            "RGBD/AngularUpdate": "0.05",

            "RGBD/LinearUpdate": "0.10",

            # Graph optimization
            "Optimizer/Strategy": "1",

            "Optimizer/GravitySigma": "0",

            # Memory
            "Mem/IncrementalMemory": "true",

            "Mem/InitWMWithAllNodes": "false",

            # 3D mapping
            "Grid/3D": "true",

            "Grid/CellSize": "0.10",

            "Grid/RangeMax": "30.0",

            "Grid/FromDepth": "false",

            "Grid/Sensor": "0",

            # Point cloud map
            "cloud_output_voxelized": True,

        }],

        arguments=[

            "-d",
            database_path,

        ],

        remappings=[

            (
# FMCW UPDATES
                "scan_cloud",
                "/fmcw/points/deskewed"
            ),

            (
                "odom",
                "/odom"
            ),

            (
                "odom_info",
                "/icp_odometry/odom_info"
            ),

        ],
    )

    # ==========================================================
    # 4. RViz2 visualization
    # ==========================================================

    rviz2 = Node(

        package="rviz2",
        executable="rviz2",

        name="rviz2",

        output="screen",

        condition=IfCondition(use_rviz),

        parameters=[{

            "use_sim_time": use_sim_time

        }],
    )

    # ==========================================================
    # 5. Launch description
    # ==========================================================

    return LaunchDescription([

        DeclareLaunchArgument(
            "use_sim_time",
            default_value="true"
        ),

        DeclareLaunchArgument(
            "use_deskewing",
            default_value="true"
        ),

        DeclareLaunchArgument(
            "use_rviz",
            default_value="true"
        ),

        DeclareLaunchArgument(
# FMCW UPDATES
            "lidar_topic",
            default_value="/fmcw/points"
        ),

        DeclareLaunchArgument(
            "imu_topic",
            default_value="/imu"
        ),

        DeclareLaunchArgument(
# FMCW UPDATES
            "frame_id",
            default_value="fmcw_lidar"
        ),

        DeclareLaunchArgument(
            "fixed_frame_id",
            default_value="world"
        ),

        DeclareLaunchArgument(
            "database_path",
# FMCW UPDATES
            default_value=os.path.expanduser(
                "~/.ros/fmcw_rtabmap.db"
            )
        ),

        lidar_deskewing,

        icp_odometry,

        rtabmap,

        rviz2,

    ])