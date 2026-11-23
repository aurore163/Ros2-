import rclpy
from rclpy.node import Node
from std_msgs.msg import String
from arm_interfaces.msg import JointAngles
from sensor_msgs.msg import JointState
class MySubscriber(Node):
    def __init__(self) -> None:
        super().__init__('my_subscriber')
        self.subscription = self.create_subscription(
            JointState,
            'joint_states',
            self.listener_callback,
            10,
        )
        self.get_logger().info('订阅者已启动，正在监听 /joint_states')

    def listener_callback(self, msg: JointState) -> None:
        if len(msg.position) != 6:
            self.get_logger().error('接收到的消息长度不为6，请检查发布者发送的消息')
            return
        self.get_logger().info(f'收到消息: {msg.position}')
        self.get_logger().info(
            f'关节名称: {msg.name}, 关节角度: {msg.position}'
        )


def main(args=None) -> None:
    rclpy.init(args=args)
    node = MySubscriber()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.shutdown()


if __name__ == '__main__':
    main()
