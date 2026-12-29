# FMCW UPDATES
from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node
import os 
from ament_index_python.packages import get_package_share_directory

def generate_launch_description():
    #use_sim_time = LaunchConfiguration('use_sim_time')
    #frame_id = LaunchConfiguration('frame_id')
    #odom_frame_id = LaunchConfiguration('odom_frame_id')
    #cloud_topic = LaunchConfiguration('cloud_topic')

    use_sim_time = True 
    #frame_id = 'world'
# FMCW UPDATES
    #odom_frame_id = 'fmcw_lidar'
    #cloud_topic = '/fmcw/points'
    lidar_topic = '/fmcw/points'
    deskewed_topic = '/fmcw/points/deskewed'
    fixed_frame = 'world'
    sensor_frame = 'fmcw_lidar'

    config_rviz = os.path.join(
        get_package_share_directory('rtabmap_demos'), 'config', 'rtab-map_isaac_sim_running.rviz'
    )

    return LaunchDescription([
        DeclareLaunchArgument(
            'use_sim_time',
            default_value='true',
            description='Use simulation/bag clock from /clock',
        ),
        DeclareLaunchArgument(
            'frame_id',
# FMCW UPDATES
            default_value='fmcw_link',
            description='Sensor/base frame ID attached to /fmcw/points',
        ),
        DeclareLaunchArgument(
            'odom_frame_id',
            default_value='odom',
            description='Odometry frame ID',
        ),
        DeclareLaunchArgument(
            'cloud_topic',
# FMCW UPDATES
            default_value='/fmcw/points',
            description='Input PointCloud2 topic',
        ),

        DeclareLaunchArgument('rtabmap_viz',  default_value='true',  description='Launch RTAB-Map UI (optional).'),
        DeclareLaunchArgument('rviz',         default_value='false', description='Launch RVIZ (optional).'),
        DeclareLaunchArgument('localization', default_value='false', description='Launch in localization mode.'),
        DeclareLaunchArgument('rviz_cfg', default_value=config_rviz,  description='Configuration path of rviz2.'),
        
# FMCW UPDATES
        # 3D ICP Odometry from FMCW PointCloud2
        Node(
            package='rtabmap_odom',
            executable='icp_odometry',
            name='icp_odometry',
            output='screen',
            parameters=[{
                'use_sim_time': use_sim_time,
                'frame_id': frame_id,
                'odom_frame_id': odom_frame_id,
                'subscribe_scan_cloud': True,
                'approx_sync': False,
# FMCW UPDATES
                # Tune ICP parameters for sparser/noisier FMCW radar point clouds
                'Icp/PointToPlane': 'true',
                'Icp/VoxelSize': '0.1',
                'Icp/MaxCorrespondenceDistance': '0.5',
                'Icp/Iterations': '30',
            }],
            remappings=[
                ('scan_cloud', cloud_topic),
            ],
        ),

        # RTAB-Map SLAM node
        Node(
            package='rtabmap_slam',
            executable='rtabmap',
            name='rtabmap',
            output='screen',
            parameters=[{
                'use_sim_time': use_sim_time,
                'frame_id': frame_id,
                'odom_frame_id': odom_frame_id,
                'subscribe_depth': False,
                'subscribe_rgb': False,
                'subscribe_stereo': False,
                'subscribe_scan': False,
                'subscribe_scan_cloud': True,
                'approx_sync': False,
                'Reg/Strategy': '1',  # 1 = ICP
                'RGBD/ProximityBySpace': 'true',
            }],
            remappings=[
                ('scan_cloud', cloud_topic),
            ],
            arguments=['--delete_db_on_start'],
        ),

        # RTAB-Map visualizer for 3D point cloud and graph inspection
        Node(
            package='rtabmap_viz',
            executable='rtabmap_viz',
            name='rtabmap_viz',
            output='screen',
            parameters=[{
                'use_sim_time': use_sim_time,
                'frame_id': frame_id,
                'odom_frame_id': odom_frame_id,
                'subscribe_scan_cloud': True,
                'approx_sync': False,
            }],
            remappings=[
                ('scan_cloud', cloud_topic),
            ],
        ),
        Node(
            package='rviz2', 
            executable='rviz2', 
            name="rviz2", 
            output='screen',
            arguments=[["-d"], [LaunchConfiguration("rviz_cfg")]]
        ),
    ])
