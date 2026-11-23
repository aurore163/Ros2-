#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



// Corresponds to arm_interfaces__msg__JointAngles

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointAngles {

    // This member is not documented.
    #[allow(missing_docs)]
    pub positions: Vec<f64>,

}



impl Default for JointAngles {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::JointAngles::default())
  }
}

impl rosidl_runtime_rs::Message for JointAngles {
  type RmwMsg = super::msg::rmw::JointAngles;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        positions: msg.positions.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        positions: msg.positions.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      positions: msg.positions
          .into_iter()
          .collect(),
    }
  }
}


