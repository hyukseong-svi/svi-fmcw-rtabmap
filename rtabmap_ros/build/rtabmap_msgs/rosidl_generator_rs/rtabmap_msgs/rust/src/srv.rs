#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};




// Corresponds to rtabmap_msgs__srv__GetMap_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMap_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub global_map: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub optimized: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub graph_only: bool,

}



impl Default for GetMap_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMap_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetMap_Request {
  type RmwMsg = super::srv::rmw::GetMap_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        global_map: msg.global_map,
        optimized: msg.optimized,
        graph_only: msg.graph_only,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      global_map: msg.global_map,
      optimized: msg.optimized,
      graph_only: msg.graph_only,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      global_map: msg.global_map,
      optimized: msg.optimized,
      graph_only: msg.graph_only,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__GetMap_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMap_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub data: super::msg::MapData,

}



impl Default for GetMap_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMap_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetMap_Response {
  type RmwMsg = super::srv::rmw::GetMap_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        data: super::msg::MapData::into_rmw_message(std::borrow::Cow::Owned(msg.data)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        data: super::msg::MapData::into_rmw_message(std::borrow::Cow::Borrowed(&msg.data)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      data: super::msg::MapData::from_rmw_message(msg.data),
    }
  }
}


// Corresponds to rtabmap_msgs__srv__GetMap2_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMap2_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub global_map: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub optimized: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub with_images: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub with_scans: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub with_user_data: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub with_grids: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub with_words: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub with_global_descriptors: bool,

}



impl Default for GetMap2_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMap2_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetMap2_Request {
  type RmwMsg = super::srv::rmw::GetMap2_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        global_map: msg.global_map,
        optimized: msg.optimized,
        with_images: msg.with_images,
        with_scans: msg.with_scans,
        with_user_data: msg.with_user_data,
        with_grids: msg.with_grids,
        with_words: msg.with_words,
        with_global_descriptors: msg.with_global_descriptors,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      global_map: msg.global_map,
      optimized: msg.optimized,
      with_images: msg.with_images,
      with_scans: msg.with_scans,
      with_user_data: msg.with_user_data,
      with_grids: msg.with_grids,
      with_words: msg.with_words,
      with_global_descriptors: msg.with_global_descriptors,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      global_map: msg.global_map,
      optimized: msg.optimized,
      with_images: msg.with_images,
      with_scans: msg.with_scans,
      with_user_data: msg.with_user_data,
      with_grids: msg.with_grids,
      with_words: msg.with_words,
      with_global_descriptors: msg.with_global_descriptors,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__GetMap2_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMap2_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub data: super::msg::MapData,

}



impl Default for GetMap2_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMap2_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetMap2_Response {
  type RmwMsg = super::srv::rmw::GetMap2_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        data: super::msg::MapData::into_rmw_message(std::borrow::Cow::Owned(msg.data)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        data: super::msg::MapData::into_rmw_message(std::borrow::Cow::Borrowed(&msg.data)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      data: super::msg::MapData::from_rmw_message(msg.data),
    }
  }
}


// Corresponds to rtabmap_msgs__srv__ListLabels_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ListLabels_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for ListLabels_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::ListLabels_Request::default())
  }
}

impl rosidl_runtime_rs::Message for ListLabels_Request {
  type RmwMsg = super::srv::rmw::ListLabels_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__ListLabels_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ListLabels_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub ids: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub labels: Vec<std::string::String>,

}



impl Default for ListLabels_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::ListLabels_Response::default())
  }
}

impl rosidl_runtime_rs::Message for ListLabels_Response {
  type RmwMsg = super::srv::rmw::ListLabels_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        ids: msg.ids.as_slice().into(),
        labels: msg.labels
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        ids: msg.ids.as_slice().into(),
        labels: msg.labels
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      ids: msg.ids.into(),
      labels: msg.labels
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
    }
  }
}


// Corresponds to rtabmap_msgs__srv__PublishMap_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PublishMap_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub global_map: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub optimized: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub graph_only: bool,

}



impl Default for PublishMap_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PublishMap_Request::default())
  }
}

impl rosidl_runtime_rs::Message for PublishMap_Request {
  type RmwMsg = super::srv::rmw::PublishMap_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        global_map: msg.global_map,
        optimized: msg.optimized,
        graph_only: msg.graph_only,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      global_map: msg.global_map,
      optimized: msg.optimized,
      graph_only: msg.graph_only,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      global_map: msg.global_map,
      optimized: msg.optimized,
      graph_only: msg.graph_only,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__PublishMap_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PublishMap_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for PublishMap_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PublishMap_Response::default())
  }
}

impl rosidl_runtime_rs::Message for PublishMap_Response {
  type RmwMsg = super::srv::rmw::PublishMap_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__ResetPose_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ResetPose_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub y: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub z: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub roll: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub pitch: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub yaw: f32,

}



impl Default for ResetPose_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::ResetPose_Request::default())
  }
}

impl rosidl_runtime_rs::Message for ResetPose_Request {
  type RmwMsg = super::srv::rmw::ResetPose_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        x: msg.x,
        y: msg.y,
        z: msg.z,
        roll: msg.roll,
        pitch: msg.pitch,
        yaw: msg.yaw,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      x: msg.x,
      y: msg.y,
      z: msg.z,
      roll: msg.roll,
      pitch: msg.pitch,
      yaw: msg.yaw,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      x: msg.x,
      y: msg.y,
      z: msg.z,
      roll: msg.roll,
      pitch: msg.pitch,
      yaw: msg.yaw,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__ResetPose_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ResetPose_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for ResetPose_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::ResetPose_Response::default())
  }
}

impl rosidl_runtime_rs::Message for ResetPose_Response {
  type RmwMsg = super::srv::rmw::ResetPose_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__SetGoal_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetGoal_Request {
    /// Set either node_id or node_label
    pub node_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub node_label: std::string::String,

    /// optional: if not set, the base frame of the robot is used
    pub frame_id: std::string::String,

}



impl Default for SetGoal_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetGoal_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetGoal_Request {
  type RmwMsg = super::srv::rmw::SetGoal_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        node_id: msg.node_id,
        node_label: msg.node_label.as_str().into(),
        frame_id: msg.frame_id.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      node_id: msg.node_id,
        node_label: msg.node_label.as_str().into(),
        frame_id: msg.frame_id.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      node_id: msg.node_id,
      node_label: msg.node_label.to_string(),
      frame_id: msg.frame_id.to_string(),
    }
  }
}


// Corresponds to rtabmap_msgs__srv__SetGoal_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetGoal_Response {
    /// response
    pub path_ids: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub path_poses: Vec<geometry_msgs::msg::Pose>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub planning_time: f32,

}



impl Default for SetGoal_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetGoal_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetGoal_Response {
  type RmwMsg = super::srv::rmw::SetGoal_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        path_ids: msg.path_ids.as_slice().into(),
        path_poses: msg.path_poses
          .into_iter()
          .map(|elem| geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        planning_time: msg.planning_time,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        path_ids: msg.path_ids.as_slice().into(),
        path_poses: msg.path_poses
          .iter()
          .map(|elem| geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      planning_time: msg.planning_time,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      path_ids: msg.path_ids.into(),
      path_poses: msg.path_poses
          .into_iter()
          .map(geometry_msgs::msg::Pose::from_rmw_message)
          .collect(),
      planning_time: msg.planning_time,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__SetLabel_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetLabel_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub node_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub node_label: std::string::String,

}



impl Default for SetLabel_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetLabel_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetLabel_Request {
  type RmwMsg = super::srv::rmw::SetLabel_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        node_id: msg.node_id,
        node_label: msg.node_label.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      node_id: msg.node_id,
        node_label: msg.node_label.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      node_id: msg.node_id,
      node_label: msg.node_label.to_string(),
    }
  }
}


// Corresponds to rtabmap_msgs__srv__SetLabel_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetLabel_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for SetLabel_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetLabel_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetLabel_Response {
  type RmwMsg = super::srv::rmw::SetLabel_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__RemoveLabel_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RemoveLabel_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub label: std::string::String,

}



impl Default for RemoveLabel_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::RemoveLabel_Request::default())
  }
}

impl rosidl_runtime_rs::Message for RemoveLabel_Request {
  type RmwMsg = super::srv::rmw::RemoveLabel_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        label: msg.label.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        label: msg.label.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      label: msg.label.to_string(),
    }
  }
}


// Corresponds to rtabmap_msgs__srv__RemoveLabel_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RemoveLabel_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for RemoveLabel_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::RemoveLabel_Response::default())
  }
}

impl rosidl_runtime_rs::Message for RemoveLabel_Response {
  type RmwMsg = super::srv::rmw::RemoveLabel_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__GetPlan_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetPlan_Request {
    /// The final node of the goal (set 0 to use pose instead)
    pub goal_node: i32,

    /// The final pose of the goal position (used only if goalNodeId=0)
    pub goal: geometry_msgs::msg::PoseStamped,

    /// How many meters from the map's graph we can plan (0=infinite)
    pub tolerance: f32,

}



impl Default for GetPlan_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetPlan_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetPlan_Request {
  type RmwMsg = super::srv::rmw::GetPlan_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        goal_node: msg.goal_node,
        goal: geometry_msgs::msg::PoseStamped::into_rmw_message(std::borrow::Cow::Owned(msg.goal)).into_owned(),
        tolerance: msg.tolerance,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      goal_node: msg.goal_node,
        goal: geometry_msgs::msg::PoseStamped::into_rmw_message(std::borrow::Cow::Borrowed(&msg.goal)).into_owned(),
      tolerance: msg.tolerance,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      goal_node: msg.goal_node,
      goal: geometry_msgs::msg::PoseStamped::from_rmw_message(msg.goal),
      tolerance: msg.tolerance,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__GetPlan_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetPlan_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub plan: super::msg::Path,

}



impl Default for GetPlan_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetPlan_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetPlan_Response {
  type RmwMsg = super::srv::rmw::GetPlan_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        plan: super::msg::Path::into_rmw_message(std::borrow::Cow::Owned(msg.plan)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        plan: super::msg::Path::into_rmw_message(std::borrow::Cow::Borrowed(&msg.plan)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      plan: super::msg::Path::from_rmw_message(msg.plan),
    }
  }
}


// Corresponds to rtabmap_msgs__srv__AddLink_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AddLink_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub link: super::msg::Link,

}



impl Default for AddLink_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::AddLink_Request::default())
  }
}

impl rosidl_runtime_rs::Message for AddLink_Request {
  type RmwMsg = super::srv::rmw::AddLink_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        link: super::msg::Link::into_rmw_message(std::borrow::Cow::Owned(msg.link)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        link: super::msg::Link::into_rmw_message(std::borrow::Cow::Borrowed(&msg.link)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      link: super::msg::Link::from_rmw_message(msg.link),
    }
  }
}


// Corresponds to rtabmap_msgs__srv__AddLink_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AddLink_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for AddLink_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::AddLink_Response::default())
  }
}

impl rosidl_runtime_rs::Message for AddLink_Response {
  type RmwMsg = super::srv::rmw::AddLink_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__GetNodeData_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetNodeData_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub ids: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub images: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub scan: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub grid: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub user_data: bool,

}



impl Default for GetNodeData_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetNodeData_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetNodeData_Request {
  type RmwMsg = super::srv::rmw::GetNodeData_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        ids: msg.ids.as_slice().into(),
        images: msg.images,
        scan: msg.scan,
        grid: msg.grid,
        user_data: msg.user_data,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        ids: msg.ids.as_slice().into(),
      images: msg.images,
      scan: msg.scan,
      grid: msg.grid,
      user_data: msg.user_data,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      ids: msg.ids.into(),
      images: msg.images,
      scan: msg.scan,
      grid: msg.grid,
      user_data: msg.user_data,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__GetNodeData_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetNodeData_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub data: Vec<super::msg::Node>,

}



impl Default for GetNodeData_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetNodeData_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetNodeData_Response {
  type RmwMsg = super::srv::rmw::GetNodeData_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        data: msg.data
          .into_iter()
          .map(|elem| super::msg::Node::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        data: msg.data
          .iter()
          .map(|elem| super::msg::Node::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      data: msg.data
          .into_iter()
          .map(super::msg::Node::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to rtabmap_msgs__srv__GetNodesInRadius_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetNodesInRadius_Request {
    /// In mapping mode (Mem/IncrementalMemory=true), if target pose
    ///   and node_id are all zeros, poses around the latest node
    ///   in the graph are returned.
    /// In localization mode (Mem/IncrementalMemory=false), if target pose
    ///   and node_id are all zeros, poses around the latest localization
    ///   pose are returned.
    /// If node_id is not zero, target pose is ignored.
    /// Node id
    pub node_id: i32,

    /// Target pose:
    pub x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub y: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub z: f32,

    /// Radius, <=0 means that RGBD/LocalRadius will be used
    /// if k is also 0. If k>0 and a radius of 0 means all nearest
    /// poses up to k.
    pub radius: f32,

    /// Maximum number of nearest poses
    pub k: i32,

}



impl Default for GetNodesInRadius_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetNodesInRadius_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetNodesInRadius_Request {
  type RmwMsg = super::srv::rmw::GetNodesInRadius_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        node_id: msg.node_id,
        x: msg.x,
        y: msg.y,
        z: msg.z,
        radius: msg.radius,
        k: msg.k,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      node_id: msg.node_id,
      x: msg.x,
      y: msg.y,
      z: msg.z,
      radius: msg.radius,
      k: msg.k,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      node_id: msg.node_id,
      x: msg.x,
      y: msg.y,
      z: msg.z,
      radius: msg.radius,
      k: msg.k,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__GetNodesInRadius_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetNodesInRadius_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub ids: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub poses: Vec<geometry_msgs::msg::Pose>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub dists_sqr: Vec<f32>,

}



impl Default for GetNodesInRadius_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetNodesInRadius_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetNodesInRadius_Response {
  type RmwMsg = super::srv::rmw::GetNodesInRadius_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        ids: msg.ids.as_slice().into(),
        poses: msg.poses
          .into_iter()
          .map(|elem| geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        dists_sqr: msg.dists_sqr.as_slice().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        ids: msg.ids.as_slice().into(),
        poses: msg.poses
          .iter()
          .map(|elem| geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        dists_sqr: msg.dists_sqr.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      ids: msg.ids.into(),
      poses: msg.poses
          .into_iter()
          .map(geometry_msgs::msg::Pose::from_rmw_message)
          .collect(),
      dists_sqr: msg.dists_sqr.into(),
    }
  }
}


// Corresponds to rtabmap_msgs__srv__LoadDatabase_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LoadDatabase_Request {
    /// Local database path on which rtabmap is running.
    /// If the path doesn't exist, a new database will be created.
    pub database_path: std::string::String,

    /// If the database already exists, data will be cleared if true.
    pub clear: bool,

}



impl Default for LoadDatabase_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::LoadDatabase_Request::default())
  }
}

impl rosidl_runtime_rs::Message for LoadDatabase_Request {
  type RmwMsg = super::srv::rmw::LoadDatabase_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        database_path: msg.database_path.as_str().into(),
        clear: msg.clear,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        database_path: msg.database_path.as_str().into(),
      clear: msg.clear,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      database_path: msg.database_path.to_string(),
      clear: msg.clear,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__LoadDatabase_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LoadDatabase_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for LoadDatabase_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::LoadDatabase_Response::default())
  }
}

impl rosidl_runtime_rs::Message for LoadDatabase_Response {
  type RmwMsg = super::srv::rmw::LoadDatabase_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__DetectMoreLoopClosures_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DetectMoreLoopClosures_Request {
    /// Cluster radius (m),     default 1 m if not set
    pub cluster_radius_max: f32,

    /// Cluster radius min (m), default 0 m if not set
    pub cluster_radius_min: f32,

    /// Cluster angle (deg),    default 0 deg if not set
    pub cluster_angle: f32,

    /// Iterations,             default 1 if not set
    pub iterations: i32,

    /// Add only intra session loop closures
    pub intra_only: bool,

    /// Add only inter session loop closures
    pub inter_only: bool,

}



impl Default for DetectMoreLoopClosures_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::DetectMoreLoopClosures_Request::default())
  }
}

impl rosidl_runtime_rs::Message for DetectMoreLoopClosures_Request {
  type RmwMsg = super::srv::rmw::DetectMoreLoopClosures_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        cluster_radius_max: msg.cluster_radius_max,
        cluster_radius_min: msg.cluster_radius_min,
        cluster_angle: msg.cluster_angle,
        iterations: msg.iterations,
        intra_only: msg.intra_only,
        inter_only: msg.inter_only,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      cluster_radius_max: msg.cluster_radius_max,
      cluster_radius_min: msg.cluster_radius_min,
      cluster_angle: msg.cluster_angle,
      iterations: msg.iterations,
      intra_only: msg.intra_only,
      inter_only: msg.inter_only,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      cluster_radius_max: msg.cluster_radius_max,
      cluster_radius_min: msg.cluster_radius_min,
      cluster_angle: msg.cluster_angle,
      iterations: msg.iterations,
      intra_only: msg.intra_only,
      inter_only: msg.inter_only,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__DetectMoreLoopClosures_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DetectMoreLoopClosures_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub detected: i32,

}



impl Default for DetectMoreLoopClosures_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::DetectMoreLoopClosures_Response::default())
  }
}

impl rosidl_runtime_rs::Message for DetectMoreLoopClosures_Response {
  type RmwMsg = super::srv::rmw::DetectMoreLoopClosures_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        detected: msg.detected,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      detected: msg.detected,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      detected: msg.detected,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__GlobalBundleAdjustment_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GlobalBundleAdjustment_Request {
    /// Optimizer type (0=g2o, 1=CVSBA), default 0
    pub type_: i32,

    /// Iterations,        default 0 (use Optimizer/Iterations already loaded in the node)
    pub iterations: i32,

    /// Pixel variance,    default 0 (use g2o/PixelVariance already loaded in the node)
    pub pixel_variance: f32,

    /// Use vocabulary matches, default false (rematch all features between frames)
    pub voc_matches: bool,

}



impl Default for GlobalBundleAdjustment_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GlobalBundleAdjustment_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GlobalBundleAdjustment_Request {
  type RmwMsg = super::srv::rmw::GlobalBundleAdjustment_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        type_: msg.type_,
        iterations: msg.iterations,
        pixel_variance: msg.pixel_variance,
        voc_matches: msg.voc_matches,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      type_: msg.type_,
      iterations: msg.iterations,
      pixel_variance: msg.pixel_variance,
      voc_matches: msg.voc_matches,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      type_: msg.type_,
      iterations: msg.iterations,
      pixel_variance: msg.pixel_variance,
      voc_matches: msg.voc_matches,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__GlobalBundleAdjustment_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GlobalBundleAdjustment_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GlobalBundleAdjustment_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GlobalBundleAdjustment_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GlobalBundleAdjustment_Response {
  type RmwMsg = super::srv::rmw::GlobalBundleAdjustment_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__CleanupLocalGrids_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CleanupLocalGrids_Request {
    /// Radius in cells around empty cell without obstacles to clear underlying obstacles, default 1 cell if not set.
    pub radius: i32,

    /// Filter also the scans, default false if not set.
    /// The filtered laser scans will be used for localization,
    /// so if dynamic obstacles have been removed, localization won't try to
    /// match them anymore. Filtering the laser scans cannot be reverted,
    /// but grids can (see DatabaseViewer->Edit menu).
    pub filter_scans: bool,

}



impl Default for CleanupLocalGrids_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::CleanupLocalGrids_Request::default())
  }
}

impl rosidl_runtime_rs::Message for CleanupLocalGrids_Request {
  type RmwMsg = super::srv::rmw::CleanupLocalGrids_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        radius: msg.radius,
        filter_scans: msg.filter_scans,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      radius: msg.radius,
      filter_scans: msg.filter_scans,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      radius: msg.radius,
      filter_scans: msg.filter_scans,
    }
  }
}


// Corresponds to rtabmap_msgs__srv__CleanupLocalGrids_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CleanupLocalGrids_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub modified: i32,

}



impl Default for CleanupLocalGrids_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::CleanupLocalGrids_Response::default())
  }
}

impl rosidl_runtime_rs::Message for CleanupLocalGrids_Response {
  type RmwMsg = super::srv::rmw::CleanupLocalGrids_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        modified: msg.modified,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      modified: msg.modified,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      modified: msg.modified,
    }
  }
}






#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__GetMap() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__GetMap
#[allow(missing_docs, non_camel_case_types)]
pub struct GetMap;

impl rosidl_runtime_rs::Service for GetMap {
    type Request = GetMap_Request;
    type Response = GetMap_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__GetMap() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__GetMap2() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__GetMap2
#[allow(missing_docs, non_camel_case_types)]
pub struct GetMap2;

impl rosidl_runtime_rs::Service for GetMap2 {
    type Request = GetMap2_Request;
    type Response = GetMap2_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__GetMap2() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__ListLabels() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__ListLabels
#[allow(missing_docs, non_camel_case_types)]
pub struct ListLabels;

impl rosidl_runtime_rs::Service for ListLabels {
    type Request = ListLabels_Request;
    type Response = ListLabels_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__ListLabels() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__PublishMap() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__PublishMap
#[allow(missing_docs, non_camel_case_types)]
pub struct PublishMap;

impl rosidl_runtime_rs::Service for PublishMap {
    type Request = PublishMap_Request;
    type Response = PublishMap_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__PublishMap() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__ResetPose() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__ResetPose
#[allow(missing_docs, non_camel_case_types)]
pub struct ResetPose;

impl rosidl_runtime_rs::Service for ResetPose {
    type Request = ResetPose_Request;
    type Response = ResetPose_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__ResetPose() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__SetGoal() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__SetGoal
#[allow(missing_docs, non_camel_case_types)]
pub struct SetGoal;

impl rosidl_runtime_rs::Service for SetGoal {
    type Request = SetGoal_Request;
    type Response = SetGoal_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__SetGoal() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__SetLabel() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__SetLabel
#[allow(missing_docs, non_camel_case_types)]
pub struct SetLabel;

impl rosidl_runtime_rs::Service for SetLabel {
    type Request = SetLabel_Request;
    type Response = SetLabel_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__SetLabel() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__RemoveLabel() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__RemoveLabel
#[allow(missing_docs, non_camel_case_types)]
pub struct RemoveLabel;

impl rosidl_runtime_rs::Service for RemoveLabel {
    type Request = RemoveLabel_Request;
    type Response = RemoveLabel_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__RemoveLabel() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__GetPlan() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__GetPlan
#[allow(missing_docs, non_camel_case_types)]
pub struct GetPlan;

impl rosidl_runtime_rs::Service for GetPlan {
    type Request = GetPlan_Request;
    type Response = GetPlan_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__GetPlan() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__AddLink() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__AddLink
#[allow(missing_docs, non_camel_case_types)]
pub struct AddLink;

impl rosidl_runtime_rs::Service for AddLink {
    type Request = AddLink_Request;
    type Response = AddLink_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__AddLink() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__GetNodeData() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__GetNodeData
#[allow(missing_docs, non_camel_case_types)]
pub struct GetNodeData;

impl rosidl_runtime_rs::Service for GetNodeData {
    type Request = GetNodeData_Request;
    type Response = GetNodeData_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__GetNodeData() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__GetNodesInRadius() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__GetNodesInRadius
#[allow(missing_docs, non_camel_case_types)]
pub struct GetNodesInRadius;

impl rosidl_runtime_rs::Service for GetNodesInRadius {
    type Request = GetNodesInRadius_Request;
    type Response = GetNodesInRadius_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__GetNodesInRadius() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__LoadDatabase() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__LoadDatabase
#[allow(missing_docs, non_camel_case_types)]
pub struct LoadDatabase;

impl rosidl_runtime_rs::Service for LoadDatabase {
    type Request = LoadDatabase_Request;
    type Response = LoadDatabase_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__LoadDatabase() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__DetectMoreLoopClosures() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__DetectMoreLoopClosures
#[allow(missing_docs, non_camel_case_types)]
pub struct DetectMoreLoopClosures;

impl rosidl_runtime_rs::Service for DetectMoreLoopClosures {
    type Request = DetectMoreLoopClosures_Request;
    type Response = DetectMoreLoopClosures_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__DetectMoreLoopClosures() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__GlobalBundleAdjustment() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__GlobalBundleAdjustment
#[allow(missing_docs, non_camel_case_types)]
pub struct GlobalBundleAdjustment;

impl rosidl_runtime_rs::Service for GlobalBundleAdjustment {
    type Request = GlobalBundleAdjustment_Request;
    type Response = GlobalBundleAdjustment_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__GlobalBundleAdjustment() }
    }
}




#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__CleanupLocalGrids() -> *const std::ffi::c_void;
}

// Corresponds to rtabmap_msgs__srv__CleanupLocalGrids
#[allow(missing_docs, non_camel_case_types)]
pub struct CleanupLocalGrids;

impl rosidl_runtime_rs::Service for CleanupLocalGrids {
    type Request = CleanupLocalGrids_Request;
    type Response = CleanupLocalGrids_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rtabmap_msgs__srv__CleanupLocalGrids() }
    }
}


