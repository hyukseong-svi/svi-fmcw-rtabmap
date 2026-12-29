# FMCW UPDATES
from launch import LaunchDescription
from launch_ros.actions import Node

def generate_launch_description():
    use_sim_time = True
# FMCW UPDATES
    lidar_topic = '/fmcw/points'
    #deskewed_topic = '/fmcw/points/deskewed'
    fixed_frame = 'world'
    sensor_frame = 'fmcw_lidar'

    # Shared ROS & RTAB-Map parameters
    rtabmap_params = {
        'use_sim_time': use_sim_time,
        'frame_id': sensor_frame,
# FMCW UPDATES
        'odom_frame_id': fixed_frame,      # Reads pose directly from /tf (world -> fmcw_lidar)
        'map_frame_id': 'map',
        'subscribe_depth': False,
        'subscribe_rgb': False,
        'subscribe_scan': False,
        'subscribe_scan_cloud': True,
        'approx_sync': False,
        'wait_for_transform': 0.2,
        
        # 3D LiDAR ICP & Mapping tuning
        'Reg/Strategy': '1',               # 1 = ICP (Point-to-Plane / Point-to-Point)
        'Icp/PointToPlane': 'true',
# FMCW UPDATES
        'Icp/VoxelSize': '0.1',            # Adjust based on your FMCW point density (in meters)
        'Icp/MaxCorrespondenceDistance': '1.0',
        'RGBD/NeighborLinkRefining': 'true',
        'RGBD/ProximityBySpace': 'true',
        'RGBD/AngularUpdate': '0.05',
        'RGBD/LinearUpdate': '0.05',
        'Mem/NotLinkedNodesKept': 'false',
        'Grid/Sensor': '0',                # 0 = Laser/PointCloud for occupancy grid
        'Grid/3D': 'true',
    }

    return LaunchDescription([
# FMCW UPDATES
        # 1. LiDAR Deskewing Node (outputs to /fmcw/points/deskewed)
        '''Node(
            package='rtabmap_util',
            executable='lidar_deskewing',
            name='lidar_deskewing',
            output='screen',
            parameters=[{
                'use_sim_time': use_sim_time,
                'fixed_frame_id': fixed_frame,
                'wait_for_transform': 0.2,
                'slerp': False,            # Set True for faster interpolation if constant velocity
            }],
            remappings=[
                ('input_cloud', lidar_topic),
            ]
        ),'''

        # 2. RTAB-Map SLAM Node
        Node(
            package='rtabmap_slam',
            executable='rtabmap',
            name='rtabmap',
            output='screen',
            arguments=['--delete_db_on_start'],
            parameters=[rtabmap_params],
            remappings=[
                #('scan_cloud', deskewed_topic),
                ('scan_cloud', lidartopic),
            ]
        ),

        # 3. RTAB-Map visualizer for 3D point cloud and graph inspection
        Node(
            package='rtabmap_viz',
            executable='rtabmap_viz',
            name='rtabmap_viz',
            output='screen',
            parameters=[rtabmap_params],
            remappings=[
                #('scan_cloud', deskewed_topic),
                ('scan_cloud', lidartopic),
            ],
        ),

        # 4. RViz2 Visualization Node
        Node(
            package='rviz2',
            executable='rviz2',
            name='rviz2',
            output='screen',
            parameters=[{'use_sim_time': use_sim_time}],
        ),
    ])
