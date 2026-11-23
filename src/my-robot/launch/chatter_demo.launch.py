from launch import LaunchDescription
from launch_ros.actions import Node


def generate_launch_description() -> LaunchDescription:
    return LaunchDescription([
        Node(
            package='my_robot',
            executable='my_publisher',
            name='my_publisher',
            output='screen',
        ),
        Node(
            package='my_robot',
            executable='my_subscriber',
            name='my_subscriber',
            output='screen',
        ),
    ])
