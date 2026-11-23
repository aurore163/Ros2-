import rclpy
from rclpy.node import Node
from std_msgs.msg import String
from arm_interfaces.msg import JointAngles
from sensor_msgs.msg import JointState
class MyPublisher(Node):
    def __init__(self) -> None:
        super().__init__('my_publisher')
        self.publisher = self.create_publisher(JointState,'joint_states',10,)
        self.counter = 0
        self.timer = self.create_timer(1.0, self.publish_message)
        self.get_logger().info('发布者已启动，正在向 /joint_angles 发送消息')

    def publish_message(self) -> None:
        msg = JointAngles()
        msg = JointState()
        msg.name = [
            'joint1',
            'joint2',
            'joint3',
            'joint4',
            'joint5',
            'joint6',
        ]
        msg.position = [0.0, 0.2, 0.4, 0.0, -0.3, 0.1]
        self.publisher.publish(msg)
        self.get_logger().info(f'发布消息: {msg.position}')
        msg.header.stamp = self.get_clock().now().to_msg()


def main(args=None) -> None:
    rclpy.init(args=args)
    node = MyPublisher()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.shutdown()


if __name__ == '__main__':
    main()
