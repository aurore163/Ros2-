#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "arm_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__arm_interfaces__msg__JointAngles() -> *const std::ffi::c_void;
}

#[link(name = "arm_interfaces__rosidl_generator_c")]
extern "C" {
    fn arm_interfaces__msg__JointAngles__init(msg: *mut JointAngles) -> bool;
    fn arm_interfaces__msg__JointAngles__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JointAngles>, size: usize) -> bool;
    fn arm_interfaces__msg__JointAngles__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JointAngles>);
    fn arm_interfaces__msg__JointAngles__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JointAngles>, out_seq: *mut rosidl_runtime_rs::Sequence<JointAngles>) -> bool;
}

// Corresponds to arm_interfaces__msg__JointAngles
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointAngles {

    // This member is not documented.
    #[allow(missing_docs)]
    pub positions: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for JointAngles {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !arm_interfaces__msg__JointAngles__init(&mut msg as *mut _) {
        panic!("Call to arm_interfaces__msg__JointAngles__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JointAngles {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { arm_interfaces__msg__JointAngles__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { arm_interfaces__msg__JointAngles__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { arm_interfaces__msg__JointAngles__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JointAngles {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JointAngles where Self: Sized {
  const TYPE_NAME: &'static str = "arm_interfaces/msg/JointAngles";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__arm_interfaces__msg__JointAngles() }
  }
}


