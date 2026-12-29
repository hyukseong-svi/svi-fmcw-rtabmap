#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



// Corresponds to rtabmap_msgs__msg__Info

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Info {
    /// RTAB-Map info with statistics
    pub header: std_msgs::msg::Header,


    // This member is not documented.
    #[allow(missing_docs)]
    pub ref_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub loop_closure_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub proximity_detection_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub landmark_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub loop_closure_transform: geometry_msgs::msg::Transform,

    /// For statistics...
    ///
    /// State (node IDs) of the current Working Memory (including STM)
    pub wm_state: Vec<i32>,

    /// std::map<int, float> posterior;
    pub posterior_keys: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub posterior_values: Vec<f32>,

    /// std::map<int, float> likelihood;
    pub likelihood_keys: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub likelihood_values: Vec<f32>,

    /// std::map<int, float> raw_likelihood;
    pub raw_likelihood_keys: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub raw_likelihood_values: Vec<f32>,

    /// std::map<int, int> weights;
    pub weights_keys: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub weights_values: Vec<i32>,

    /// std::map<int, std::string> labels;
    pub labels_keys: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub labels_values: Vec<std::string::String>,

    /// std::map<std::string, float> stats
    pub stats_keys: Vec<std::string::String>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stats_values: Vec<f32>,

    /// std::vector<int> local_path
    pub local_path: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub current_goal_id: i32,

    /// std::vector<int> odomCache
    pub odom_cache: super::msg::MapGraph,

}



impl Default for Info {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::Info::default())
  }
}

impl rosidl_runtime_rs::Message for Info {
  type RmwMsg = super::msg::rmw::Info;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        ref_id: msg.ref_id,
        loop_closure_id: msg.loop_closure_id,
        proximity_detection_id: msg.proximity_detection_id,
        landmark_id: msg.landmark_id,
        loop_closure_transform: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Owned(msg.loop_closure_transform)).into_owned(),
        wm_state: msg.wm_state.as_slice().into(),
        posterior_keys: msg.posterior_keys.as_slice().into(),
        posterior_values: msg.posterior_values.as_slice().into(),
        likelihood_keys: msg.likelihood_keys.as_slice().into(),
        likelihood_values: msg.likelihood_values.as_slice().into(),
        raw_likelihood_keys: msg.raw_likelihood_keys.as_slice().into(),
        raw_likelihood_values: msg.raw_likelihood_values.as_slice().into(),
        weights_keys: msg.weights_keys.as_slice().into(),
        weights_values: msg.weights_values.as_slice().into(),
        labels_keys: msg.labels_keys.as_slice().into(),
        labels_values: msg.labels_values
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
        stats_keys: msg.stats_keys
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
        stats_values: msg.stats_values.as_slice().into(),
        local_path: msg.local_path.as_slice().into(),
        current_goal_id: msg.current_goal_id,
        odom_cache: super::msg::MapGraph::into_rmw_message(std::borrow::Cow::Owned(msg.odom_cache)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      ref_id: msg.ref_id,
      loop_closure_id: msg.loop_closure_id,
      proximity_detection_id: msg.proximity_detection_id,
      landmark_id: msg.landmark_id,
        loop_closure_transform: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Borrowed(&msg.loop_closure_transform)).into_owned(),
        wm_state: msg.wm_state.as_slice().into(),
        posterior_keys: msg.posterior_keys.as_slice().into(),
        posterior_values: msg.posterior_values.as_slice().into(),
        likelihood_keys: msg.likelihood_keys.as_slice().into(),
        likelihood_values: msg.likelihood_values.as_slice().into(),
        raw_likelihood_keys: msg.raw_likelihood_keys.as_slice().into(),
        raw_likelihood_values: msg.raw_likelihood_values.as_slice().into(),
        weights_keys: msg.weights_keys.as_slice().into(),
        weights_values: msg.weights_values.as_slice().into(),
        labels_keys: msg.labels_keys.as_slice().into(),
        labels_values: msg.labels_values
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
        stats_keys: msg.stats_keys
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
        stats_values: msg.stats_values.as_slice().into(),
        local_path: msg.local_path.as_slice().into(),
      current_goal_id: msg.current_goal_id,
        odom_cache: super::msg::MapGraph::into_rmw_message(std::borrow::Cow::Borrowed(&msg.odom_cache)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      ref_id: msg.ref_id,
      loop_closure_id: msg.loop_closure_id,
      proximity_detection_id: msg.proximity_detection_id,
      landmark_id: msg.landmark_id,
      loop_closure_transform: geometry_msgs::msg::Transform::from_rmw_message(msg.loop_closure_transform),
      wm_state: msg.wm_state.into(),
      posterior_keys: msg.posterior_keys.into(),
      posterior_values: msg.posterior_values.into(),
      likelihood_keys: msg.likelihood_keys.into(),
      likelihood_values: msg.likelihood_values.into(),
      raw_likelihood_keys: msg.raw_likelihood_keys.into(),
      raw_likelihood_values: msg.raw_likelihood_values.into(),
      weights_keys: msg.weights_keys.into(),
      weights_values: msg.weights_values.into(),
      labels_keys: msg.labels_keys.into(),
      labels_values: msg.labels_values
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
      stats_keys: msg.stats_keys
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
      stats_values: msg.stats_values.into(),
      local_path: msg.local_path.into(),
      current_goal_id: msg.current_goal_id,
      odom_cache: super::msg::MapGraph::from_rmw_message(msg.odom_cache),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__KeyPoint
/// class cv::KeyPoint
/// {
///     Point2f pt;
///     float size;
///     float angle;
///     float response;
///     int octave;
///     int class_id;
/// }

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct KeyPoint {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pt: super::msg::Point2f,


    // This member is not documented.
    #[allow(missing_docs)]
    pub size: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub angle: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub response: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub octave: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub class_id: i32,

}



impl Default for KeyPoint {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::KeyPoint::default())
  }
}

impl rosidl_runtime_rs::Message for KeyPoint {
  type RmwMsg = super::msg::rmw::KeyPoint;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pt: super::msg::Point2f::into_rmw_message(std::borrow::Cow::Owned(msg.pt)).into_owned(),
        size: msg.size,
        angle: msg.angle,
        response: msg.response,
        octave: msg.octave,
        class_id: msg.class_id,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pt: super::msg::Point2f::into_rmw_message(std::borrow::Cow::Borrowed(&msg.pt)).into_owned(),
      size: msg.size,
      angle: msg.angle,
      response: msg.response,
      octave: msg.octave,
      class_id: msg.class_id,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      pt: super::msg::Point2f::from_rmw_message(msg.pt),
      size: msg.size,
      angle: msg.angle,
      response: msg.response,
      octave: msg.octave,
      class_id: msg.class_id,
    }
  }
}


// Corresponds to rtabmap_msgs__msg__GlobalDescriptor

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GlobalDescriptor {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,

    /// compressed global descriptor
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub type_: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub info: Vec<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub data: Vec<u8>,

}



impl Default for GlobalDescriptor {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::GlobalDescriptor::default())
  }
}

impl rosidl_runtime_rs::Message for GlobalDescriptor {
  type RmwMsg = super::msg::rmw::GlobalDescriptor;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        type_: msg.type_,
        info: msg.info.as_slice().into(),
        data: msg.data.as_slice().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      type_: msg.type_,
        info: msg.info.as_slice().into(),
        data: msg.data.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      type_: msg.type_,
      info: msg.info.into(),
      data: msg.data.into(),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__ScanDescriptor

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ScanDescriptor {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,

    /// scan or scan_cloud is set
    pub scan: sensor_msgs::msg::LaserScan,


    // This member is not documented.
    #[allow(missing_docs)]
    pub scan_cloud: sensor_msgs::msg::PointCloud2,


    // This member is not documented.
    #[allow(missing_docs)]
    pub global_descriptor: super::msg::GlobalDescriptor,

}



impl Default for ScanDescriptor {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ScanDescriptor::default())
  }
}

impl rosidl_runtime_rs::Message for ScanDescriptor {
  type RmwMsg = super::msg::rmw::ScanDescriptor;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        scan: sensor_msgs::msg::LaserScan::into_rmw_message(std::borrow::Cow::Owned(msg.scan)).into_owned(),
        scan_cloud: sensor_msgs::msg::PointCloud2::into_rmw_message(std::borrow::Cow::Owned(msg.scan_cloud)).into_owned(),
        global_descriptor: super::msg::GlobalDescriptor::into_rmw_message(std::borrow::Cow::Owned(msg.global_descriptor)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        scan: sensor_msgs::msg::LaserScan::into_rmw_message(std::borrow::Cow::Borrowed(&msg.scan)).into_owned(),
        scan_cloud: sensor_msgs::msg::PointCloud2::into_rmw_message(std::borrow::Cow::Borrowed(&msg.scan_cloud)).into_owned(),
        global_descriptor: super::msg::GlobalDescriptor::into_rmw_message(std::borrow::Cow::Borrowed(&msg.global_descriptor)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      scan: sensor_msgs::msg::LaserScan::from_rmw_message(msg.scan),
      scan_cloud: sensor_msgs::msg::PointCloud2::from_rmw_message(msg.scan_cloud),
      global_descriptor: super::msg::GlobalDescriptor::from_rmw_message(msg.global_descriptor),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__MapData

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MapData {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,

    /// Optimized graph
    pub graph: super::msg::MapGraph,

    /// Graph data
    pub nodes: Vec<super::msg::Node>,

}



impl Default for MapData {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::MapData::default())
  }
}

impl rosidl_runtime_rs::Message for MapData {
  type RmwMsg = super::msg::rmw::MapData;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        graph: super::msg::MapGraph::into_rmw_message(std::borrow::Cow::Owned(msg.graph)).into_owned(),
        nodes: msg.nodes
          .into_iter()
          .map(|elem| super::msg::Node::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        graph: super::msg::MapGraph::into_rmw_message(std::borrow::Cow::Borrowed(&msg.graph)).into_owned(),
        nodes: msg.nodes
          .iter()
          .map(|elem| super::msg::Node::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      graph: super::msg::MapGraph::from_rmw_message(msg.graph),
      nodes: msg.nodes
          .into_iter()
          .map(super::msg::Node::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__MapGraph

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MapGraph {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,

    /// /map to /odom transform
    /// Always identity when the graph is optimized from the latest pose.
    pub map_to_odom: geometry_msgs::msg::Transform,

    /// The poses
    pub poses_id: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub poses: Vec<geometry_msgs::msg::Pose>,

    /// The links
    pub links: Vec<super::msg::Link>,

}



impl Default for MapGraph {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::MapGraph::default())
  }
}

impl rosidl_runtime_rs::Message for MapGraph {
  type RmwMsg = super::msg::rmw::MapGraph;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        map_to_odom: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Owned(msg.map_to_odom)).into_owned(),
        poses_id: msg.poses_id.as_slice().into(),
        poses: msg.poses
          .into_iter()
          .map(|elem| geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        links: msg.links
          .into_iter()
          .map(|elem| super::msg::Link::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        map_to_odom: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Borrowed(&msg.map_to_odom)).into_owned(),
        poses_id: msg.poses_id.as_slice().into(),
        poses: msg.poses
          .iter()
          .map(|elem| geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        links: msg.links
          .iter()
          .map(|elem| super::msg::Link::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      map_to_odom: geometry_msgs::msg::Transform::from_rmw_message(msg.map_to_odom),
      poses_id: msg.poses_id.into(),
      poses: msg.poses
          .into_iter()
          .map(geometry_msgs::msg::Pose::from_rmw_message)
          .collect(),
      links: msg.links
          .into_iter()
          .map(super::msg::Link::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__Node
/// class rtabmap::Signature

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Node {

    // This member is not documented.
    #[allow(missing_docs)]
    pub id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub map_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub weight: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub label: std::string::String,

    /// Pose from odometry not corrected
    pub pose: geometry_msgs::msg::Pose,

    /// std::multimap<wordId, index>
    /// std::vector<cv::Keypoint>
    /// std::vector<cv::Point3f>
    pub word_id_keys: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub word_id_values: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub word_kpts: Vec<super::msg::KeyPoint>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub word_pts: Vec<super::msg::Point3f>,

    /// compressed descriptors
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub word_descriptors: Vec<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub data: super::msg::SensorData,

}



impl Default for Node {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::Node::default())
  }
}

impl rosidl_runtime_rs::Message for Node {
  type RmwMsg = super::msg::rmw::Node;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        id: msg.id,
        map_id: msg.map_id,
        weight: msg.weight,
        stamp: msg.stamp,
        label: msg.label.as_str().into(),
        pose: geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Owned(msg.pose)).into_owned(),
        word_id_keys: msg.word_id_keys.as_slice().into(),
        word_id_values: msg.word_id_values.as_slice().into(),
        word_kpts: msg.word_kpts
          .into_iter()
          .map(|elem| super::msg::KeyPoint::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        word_pts: msg.word_pts
          .into_iter()
          .map(|elem| super::msg::Point3f::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        word_descriptors: msg.word_descriptors.as_slice().into(),
        data: super::msg::SensorData::into_rmw_message(std::borrow::Cow::Owned(msg.data)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      id: msg.id,
      map_id: msg.map_id,
      weight: msg.weight,
      stamp: msg.stamp,
        label: msg.label.as_str().into(),
        pose: geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Borrowed(&msg.pose)).into_owned(),
        word_id_keys: msg.word_id_keys.as_slice().into(),
        word_id_values: msg.word_id_values.as_slice().into(),
        word_kpts: msg.word_kpts
          .iter()
          .map(|elem| super::msg::KeyPoint::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        word_pts: msg.word_pts
          .iter()
          .map(|elem| super::msg::Point3f::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        word_descriptors: msg.word_descriptors.as_slice().into(),
        data: super::msg::SensorData::into_rmw_message(std::borrow::Cow::Borrowed(&msg.data)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      id: msg.id,
      map_id: msg.map_id,
      weight: msg.weight,
      stamp: msg.stamp,
      label: msg.label.to_string(),
      pose: geometry_msgs::msg::Pose::from_rmw_message(msg.pose),
      word_id_keys: msg.word_id_keys.into(),
      word_id_values: msg.word_id_values.into(),
      word_kpts: msg.word_kpts
          .into_iter()
          .map(super::msg::KeyPoint::from_rmw_message)
          .collect(),
      word_pts: msg.word_pts
          .into_iter()
          .map(super::msg::Point3f::from_rmw_message)
          .collect(),
      word_descriptors: msg.word_descriptors.into(),
      data: super::msg::SensorData::from_rmw_message(msg.data),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__SensorData
/// class rtabmap::SensorData

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SensorData {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,

    /// For RGB-D, left corresponds to rgb camera, and right corresponds to depth camera.
    /// Raw images
    pub left: sensor_msgs::msg::Image,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right: sensor_msgs::msg::Image,

    /// Compressed images
    /// use rtabmap::uncompressImage() from "rtabmap/core/Compression.h"
    /// right_compressed holds a depth image in rtabmap's format (see Mem/DepthCompressionFormat),
    /// not readable by image_transport plugins: see
    /// rtabmap_conversions::rtabmapToCompressedDepthTransport() to convert it without
    /// decompression to compressed_depth_image_transport's format.
    pub left_compressed: Vec<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_compressed: Vec<u8>,

    /// Camera info
    pub left_camera_info: Vec<sensor_msgs::msg::CameraInfo>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_camera_info: Vec<sensor_msgs::msg::CameraInfo>,

    /// Transform from base frame to camera frame
    pub local_transform: Vec<geometry_msgs::msg::Transform>,

    /// raw 2d or 3D laser scan
    pub laser_scan: sensor_msgs::msg::PointCloud2,

    /// compressed 2D or 3D laser scan
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub laser_scan_compressed: Vec<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub laser_scan_max_pts: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub laser_scan_max_range: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub laser_scan_format: i32,

    /// local transform (base frame -> laser frame)
    pub laser_scan_local_transform: geometry_msgs::msg::Transform,

    /// compressed user data
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub user_data: Vec<u8>,

    /// compressed occupancy grid
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub grid_ground: Vec<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub grid_obstacles: Vec<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub grid_empty_cells: Vec<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub grid_cell_size: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub grid_view_point: super::msg::Point3f,

    /// Local features
    pub key_points: Vec<super::msg::KeyPoint>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub points: Vec<super::msg::Point3f>,

    /// compressed descriptors
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub descriptors: Vec<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub global_descriptors: Vec<super::msg::GlobalDescriptor>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub env_sensors: Vec<super::msg::EnvSensor>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub imu: sensor_msgs::msg::Imu,


    // This member is not documented.
    #[allow(missing_docs)]
    pub imu_local_transform: geometry_msgs::msg::Transform,


    // This member is not documented.
    #[allow(missing_docs)]
    pub landmarks: Vec<super::msg::LandmarkDetection>,

    /// Ground truth
    pub ground_truth_pose: geometry_msgs::msg::Pose,

    /// GPS
    pub gps: super::msg::GPS,

}



impl Default for SensorData {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::SensorData::default())
  }
}

impl rosidl_runtime_rs::Message for SensorData {
  type RmwMsg = super::msg::rmw::SensorData;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        left: sensor_msgs::msg::Image::into_rmw_message(std::borrow::Cow::Owned(msg.left)).into_owned(),
        right: sensor_msgs::msg::Image::into_rmw_message(std::borrow::Cow::Owned(msg.right)).into_owned(),
        left_compressed: msg.left_compressed.as_slice().into(),
        right_compressed: msg.right_compressed.as_slice().into(),
        left_camera_info: msg.left_camera_info
          .into_iter()
          .map(|elem| sensor_msgs::msg::CameraInfo::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        right_camera_info: msg.right_camera_info
          .into_iter()
          .map(|elem| sensor_msgs::msg::CameraInfo::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        local_transform: msg.local_transform
          .into_iter()
          .map(|elem| geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        laser_scan: sensor_msgs::msg::PointCloud2::into_rmw_message(std::borrow::Cow::Owned(msg.laser_scan)).into_owned(),
        laser_scan_compressed: msg.laser_scan_compressed.as_slice().into(),
        laser_scan_max_pts: msg.laser_scan_max_pts,
        laser_scan_max_range: msg.laser_scan_max_range,
        laser_scan_format: msg.laser_scan_format,
        laser_scan_local_transform: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Owned(msg.laser_scan_local_transform)).into_owned(),
        user_data: msg.user_data.as_slice().into(),
        grid_ground: msg.grid_ground.as_slice().into(),
        grid_obstacles: msg.grid_obstacles.as_slice().into(),
        grid_empty_cells: msg.grid_empty_cells.as_slice().into(),
        grid_cell_size: msg.grid_cell_size,
        grid_view_point: super::msg::Point3f::into_rmw_message(std::borrow::Cow::Owned(msg.grid_view_point)).into_owned(),
        key_points: msg.key_points
          .into_iter()
          .map(|elem| super::msg::KeyPoint::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        points: msg.points
          .into_iter()
          .map(|elem| super::msg::Point3f::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        descriptors: msg.descriptors.as_slice().into(),
        global_descriptors: msg.global_descriptors
          .into_iter()
          .map(|elem| super::msg::GlobalDescriptor::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        env_sensors: msg.env_sensors
          .into_iter()
          .map(|elem| super::msg::EnvSensor::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        imu: sensor_msgs::msg::Imu::into_rmw_message(std::borrow::Cow::Owned(msg.imu)).into_owned(),
        imu_local_transform: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Owned(msg.imu_local_transform)).into_owned(),
        landmarks: msg.landmarks
          .into_iter()
          .map(|elem| super::msg::LandmarkDetection::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        ground_truth_pose: geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Owned(msg.ground_truth_pose)).into_owned(),
        gps: super::msg::GPS::into_rmw_message(std::borrow::Cow::Owned(msg.gps)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        left: sensor_msgs::msg::Image::into_rmw_message(std::borrow::Cow::Borrowed(&msg.left)).into_owned(),
        right: sensor_msgs::msg::Image::into_rmw_message(std::borrow::Cow::Borrowed(&msg.right)).into_owned(),
        left_compressed: msg.left_compressed.as_slice().into(),
        right_compressed: msg.right_compressed.as_slice().into(),
        left_camera_info: msg.left_camera_info
          .iter()
          .map(|elem| sensor_msgs::msg::CameraInfo::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        right_camera_info: msg.right_camera_info
          .iter()
          .map(|elem| sensor_msgs::msg::CameraInfo::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        local_transform: msg.local_transform
          .iter()
          .map(|elem| geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        laser_scan: sensor_msgs::msg::PointCloud2::into_rmw_message(std::borrow::Cow::Borrowed(&msg.laser_scan)).into_owned(),
        laser_scan_compressed: msg.laser_scan_compressed.as_slice().into(),
      laser_scan_max_pts: msg.laser_scan_max_pts,
      laser_scan_max_range: msg.laser_scan_max_range,
      laser_scan_format: msg.laser_scan_format,
        laser_scan_local_transform: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Borrowed(&msg.laser_scan_local_transform)).into_owned(),
        user_data: msg.user_data.as_slice().into(),
        grid_ground: msg.grid_ground.as_slice().into(),
        grid_obstacles: msg.grid_obstacles.as_slice().into(),
        grid_empty_cells: msg.grid_empty_cells.as_slice().into(),
      grid_cell_size: msg.grid_cell_size,
        grid_view_point: super::msg::Point3f::into_rmw_message(std::borrow::Cow::Borrowed(&msg.grid_view_point)).into_owned(),
        key_points: msg.key_points
          .iter()
          .map(|elem| super::msg::KeyPoint::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        points: msg.points
          .iter()
          .map(|elem| super::msg::Point3f::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        descriptors: msg.descriptors.as_slice().into(),
        global_descriptors: msg.global_descriptors
          .iter()
          .map(|elem| super::msg::GlobalDescriptor::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        env_sensors: msg.env_sensors
          .iter()
          .map(|elem| super::msg::EnvSensor::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        imu: sensor_msgs::msg::Imu::into_rmw_message(std::borrow::Cow::Borrowed(&msg.imu)).into_owned(),
        imu_local_transform: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Borrowed(&msg.imu_local_transform)).into_owned(),
        landmarks: msg.landmarks
          .iter()
          .map(|elem| super::msg::LandmarkDetection::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        ground_truth_pose: geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Borrowed(&msg.ground_truth_pose)).into_owned(),
        gps: super::msg::GPS::into_rmw_message(std::borrow::Cow::Borrowed(&msg.gps)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      left: sensor_msgs::msg::Image::from_rmw_message(msg.left),
      right: sensor_msgs::msg::Image::from_rmw_message(msg.right),
      left_compressed: msg.left_compressed.into(),
      right_compressed: msg.right_compressed.into(),
      left_camera_info: msg.left_camera_info
          .into_iter()
          .map(sensor_msgs::msg::CameraInfo::from_rmw_message)
          .collect(),
      right_camera_info: msg.right_camera_info
          .into_iter()
          .map(sensor_msgs::msg::CameraInfo::from_rmw_message)
          .collect(),
      local_transform: msg.local_transform
          .into_iter()
          .map(geometry_msgs::msg::Transform::from_rmw_message)
          .collect(),
      laser_scan: sensor_msgs::msg::PointCloud2::from_rmw_message(msg.laser_scan),
      laser_scan_compressed: msg.laser_scan_compressed.into(),
      laser_scan_max_pts: msg.laser_scan_max_pts,
      laser_scan_max_range: msg.laser_scan_max_range,
      laser_scan_format: msg.laser_scan_format,
      laser_scan_local_transform: geometry_msgs::msg::Transform::from_rmw_message(msg.laser_scan_local_transform),
      user_data: msg.user_data.into(),
      grid_ground: msg.grid_ground.into(),
      grid_obstacles: msg.grid_obstacles.into(),
      grid_empty_cells: msg.grid_empty_cells.into(),
      grid_cell_size: msg.grid_cell_size,
      grid_view_point: super::msg::Point3f::from_rmw_message(msg.grid_view_point),
      key_points: msg.key_points
          .into_iter()
          .map(super::msg::KeyPoint::from_rmw_message)
          .collect(),
      points: msg.points
          .into_iter()
          .map(super::msg::Point3f::from_rmw_message)
          .collect(),
      descriptors: msg.descriptors.into(),
      global_descriptors: msg.global_descriptors
          .into_iter()
          .map(super::msg::GlobalDescriptor::from_rmw_message)
          .collect(),
      env_sensors: msg.env_sensors
          .into_iter()
          .map(super::msg::EnvSensor::from_rmw_message)
          .collect(),
      imu: sensor_msgs::msg::Imu::from_rmw_message(msg.imu),
      imu_local_transform: geometry_msgs::msg::Transform::from_rmw_message(msg.imu_local_transform),
      landmarks: msg.landmarks
          .into_iter()
          .map(super::msg::LandmarkDetection::from_rmw_message)
          .collect(),
      ground_truth_pose: geometry_msgs::msg::Pose::from_rmw_message(msg.ground_truth_pose),
      gps: super::msg::GPS::from_rmw_message(msg.gps),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__Link
/// class rtabmap::Link
/// {
///    int from;
///    int to;
///    Type type;
///    Transform transform;
///    cv::Mat(6,6,CV_64FC1) information;
/// }

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Link {

    // This member is not documented.
    #[allow(missing_docs)]
    pub from_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub to_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub type_: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub transform: geometry_msgs::msg::Transform,


    // This member is not documented.
    #[allow(missing_docs)]
    #[cfg_attr(feature = "serde", serde(with = "serde_big_array::BigArray"))]
    pub information: [f64; 36],

}



impl Default for Link {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::Link::default())
  }
}

impl rosidl_runtime_rs::Message for Link {
  type RmwMsg = super::msg::rmw::Link;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        from_id: msg.from_id,
        to_id: msg.to_id,
        type_: msg.type_,
        transform: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Owned(msg.transform)).into_owned(),
        information: msg.information,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      from_id: msg.from_id,
      to_id: msg.to_id,
      type_: msg.type_,
        transform: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Borrowed(&msg.transform)).into_owned(),
        information: msg.information,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      from_id: msg.from_id,
      to_id: msg.to_id,
      type_: msg.type_,
      transform: geometry_msgs::msg::Transform::from_rmw_message(msg.transform),
      information: msg.information,
    }
  }
}


// Corresponds to rtabmap_msgs__msg__LandmarkDetection

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LandmarkDetection {
    /// header.stamp: the timestamp of the detection (e.g. image timestamp)
    /// header.frame_id: the base frame of pose (e.g., camera optical frame)
    pub header: std_msgs::msg::Header,

    /// Landmark's frame id
    pub landmark_frame_id: std::string::String,

    /// Landmark's unique ID: should be >0
    pub id: i32,

    /// Size in meters of the landmark/tag (optional, set 0 to not use it).
    pub size: f32,

    /// Pose of the landmark in header.frame_id frame.
    /// If covariance is unknown, keep it as null matrix.
    /// rtabmap_slam/rtabmap's landmark_angular_variance and
    /// landmark_linear_variance parameters can be used
    /// for convenience if covariance is null.
    pub pose: geometry_msgs::msg::PoseWithCovariance,

}



impl Default for LandmarkDetection {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::LandmarkDetection::default())
  }
}

impl rosidl_runtime_rs::Message for LandmarkDetection {
  type RmwMsg = super::msg::rmw::LandmarkDetection;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        landmark_frame_id: msg.landmark_frame_id.as_str().into(),
        id: msg.id,
        size: msg.size,
        pose: geometry_msgs::msg::PoseWithCovariance::into_rmw_message(std::borrow::Cow::Owned(msg.pose)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        landmark_frame_id: msg.landmark_frame_id.as_str().into(),
      id: msg.id,
      size: msg.size,
        pose: geometry_msgs::msg::PoseWithCovariance::into_rmw_message(std::borrow::Cow::Borrowed(&msg.pose)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      landmark_frame_id: msg.landmark_frame_id.to_string(),
      id: msg.id,
      size: msg.size,
      pose: geometry_msgs::msg::PoseWithCovariance::from_rmw_message(msg.pose),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__LandmarkDetections

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LandmarkDetections {
    /// header.stamp: the timestamp of the detection (e.g. image timestamp)
    /// header.frame_id: the base frame of pose (e.g., camera optical frame)
    pub header: std_msgs::msg::Header,


    // This member is not documented.
    #[allow(missing_docs)]
    pub landmarks: Vec<super::msg::LandmarkDetection>,

}



impl Default for LandmarkDetections {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::LandmarkDetections::default())
  }
}

impl rosidl_runtime_rs::Message for LandmarkDetections {
  type RmwMsg = super::msg::rmw::LandmarkDetections;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        landmarks: msg.landmarks
          .into_iter()
          .map(|elem| super::msg::LandmarkDetection::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        landmarks: msg.landmarks
          .iter()
          .map(|elem| super::msg::LandmarkDetection::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      landmarks: msg.landmarks
          .into_iter()
          .map(super::msg::LandmarkDetection::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__OdomInfo

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct OdomInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,


    // This member is not documented.
    #[allow(missing_docs)]
    pub lost: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub matches: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub inliers: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub icp_inliers_ratio: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub icp_rotation: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub icp_translation: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub icp_structural_complexity: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub icp_structural_distribution: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub icp_correspondences: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    #[cfg_attr(feature = "serde", serde(with = "serde_big_array::BigArray"))]
    pub covariance: [f64; 36],


    // This member is not documented.
    #[allow(missing_docs)]
    pub features: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_map_size: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_scan_map_size: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_key_frames: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_bundle_outliers: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_bundle_constraints: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_bundle_time: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_bundle_avg_inlier_distance: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_bundle_max_key_frames_for_inlier: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub key_frame_added: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub time_estimation: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub time_particle_filtering: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub interval: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub distance_travelled: f32,

    /// MB
    pub memory_usage: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub gravity_roll_error: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub gravity_pitch_error: f32,

    /// Local bundle camera ids
    pub local_bundle_ids: Vec<i32>,

    /// Local bundle camera models
    pub local_bundle_models: Vec<super::msg::CameraModels>,

    /// Local bundle camera poses
    pub local_bundle_poses: Vec<geometry_msgs::msg::Pose>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub transform: geometry_msgs::msg::Transform,


    // This member is not documented.
    #[allow(missing_docs)]
    pub transform_filtered: geometry_msgs::msg::Transform,


    // This member is not documented.
    #[allow(missing_docs)]
    pub transform_ground_truth: geometry_msgs::msg::Transform,


    // This member is not documented.
    #[allow(missing_docs)]
    pub guess: geometry_msgs::msg::Transform,

    /// 0=F2M, 1=F2F
    pub type_: i32,

    /// F2M odometry
    ///   std::multimap<int, cv::KeyPoint> words;
    ///   std::vector<int> wordMatches;
    ///   std::vector<int> wordInliers;
    pub words_keys: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub words_values: Vec<super::msg::KeyPoint>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub word_matches: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub word_inliers: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_map_keys: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_map_values: Vec<super::msg::Point3f>,

    /// local scan map data
    pub local_scan_map: sensor_msgs::msg::PointCloud2,

    /// F2F odometry
    ///   std::vector<cv::Point2f> ref_corners;
    ///   std::vector<cv::Point2f> new_corners;
    ///   std::vector<int> corner_inliers;
    pub ref_corners: Vec<super::msg::Point2f>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub new_corners: Vec<super::msg::Point2f>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub corner_inliers: Vec<i32>,

}



impl Default for OdomInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::OdomInfo::default())
  }
}

impl rosidl_runtime_rs::Message for OdomInfo {
  type RmwMsg = super::msg::rmw::OdomInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        lost: msg.lost,
        matches: msg.matches,
        inliers: msg.inliers,
        icp_inliers_ratio: msg.icp_inliers_ratio,
        icp_rotation: msg.icp_rotation,
        icp_translation: msg.icp_translation,
        icp_structural_complexity: msg.icp_structural_complexity,
        icp_structural_distribution: msg.icp_structural_distribution,
        icp_correspondences: msg.icp_correspondences,
        covariance: msg.covariance,
        features: msg.features,
        local_map_size: msg.local_map_size,
        local_scan_map_size: msg.local_scan_map_size,
        local_key_frames: msg.local_key_frames,
        local_bundle_outliers: msg.local_bundle_outliers,
        local_bundle_constraints: msg.local_bundle_constraints,
        local_bundle_time: msg.local_bundle_time,
        local_bundle_avg_inlier_distance: msg.local_bundle_avg_inlier_distance,
        local_bundle_max_key_frames_for_inlier: msg.local_bundle_max_key_frames_for_inlier,
        key_frame_added: msg.key_frame_added,
        time_estimation: msg.time_estimation,
        time_particle_filtering: msg.time_particle_filtering,
        stamp: msg.stamp,
        interval: msg.interval,
        distance_travelled: msg.distance_travelled,
        memory_usage: msg.memory_usage,
        gravity_roll_error: msg.gravity_roll_error,
        gravity_pitch_error: msg.gravity_pitch_error,
        local_bundle_ids: msg.local_bundle_ids.as_slice().into(),
        local_bundle_models: msg.local_bundle_models
          .into_iter()
          .map(|elem| super::msg::CameraModels::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        local_bundle_poses: msg.local_bundle_poses
          .into_iter()
          .map(|elem| geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        transform: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Owned(msg.transform)).into_owned(),
        transform_filtered: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Owned(msg.transform_filtered)).into_owned(),
        transform_ground_truth: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Owned(msg.transform_ground_truth)).into_owned(),
        guess: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Owned(msg.guess)).into_owned(),
        type_: msg.type_,
        words_keys: msg.words_keys.as_slice().into(),
        words_values: msg.words_values
          .into_iter()
          .map(|elem| super::msg::KeyPoint::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        word_matches: msg.word_matches.as_slice().into(),
        word_inliers: msg.word_inliers.as_slice().into(),
        local_map_keys: msg.local_map_keys.as_slice().into(),
        local_map_values: msg.local_map_values
          .into_iter()
          .map(|elem| super::msg::Point3f::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        local_scan_map: sensor_msgs::msg::PointCloud2::into_rmw_message(std::borrow::Cow::Owned(msg.local_scan_map)).into_owned(),
        ref_corners: msg.ref_corners
          .into_iter()
          .map(|elem| super::msg::Point2f::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        new_corners: msg.new_corners
          .into_iter()
          .map(|elem| super::msg::Point2f::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        corner_inliers: msg.corner_inliers.as_slice().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      lost: msg.lost,
      matches: msg.matches,
      inliers: msg.inliers,
      icp_inliers_ratio: msg.icp_inliers_ratio,
      icp_rotation: msg.icp_rotation,
      icp_translation: msg.icp_translation,
      icp_structural_complexity: msg.icp_structural_complexity,
      icp_structural_distribution: msg.icp_structural_distribution,
      icp_correspondences: msg.icp_correspondences,
        covariance: msg.covariance,
      features: msg.features,
      local_map_size: msg.local_map_size,
      local_scan_map_size: msg.local_scan_map_size,
      local_key_frames: msg.local_key_frames,
      local_bundle_outliers: msg.local_bundle_outliers,
      local_bundle_constraints: msg.local_bundle_constraints,
      local_bundle_time: msg.local_bundle_time,
      local_bundle_avg_inlier_distance: msg.local_bundle_avg_inlier_distance,
      local_bundle_max_key_frames_for_inlier: msg.local_bundle_max_key_frames_for_inlier,
      key_frame_added: msg.key_frame_added,
      time_estimation: msg.time_estimation,
      time_particle_filtering: msg.time_particle_filtering,
      stamp: msg.stamp,
      interval: msg.interval,
      distance_travelled: msg.distance_travelled,
      memory_usage: msg.memory_usage,
      gravity_roll_error: msg.gravity_roll_error,
      gravity_pitch_error: msg.gravity_pitch_error,
        local_bundle_ids: msg.local_bundle_ids.as_slice().into(),
        local_bundle_models: msg.local_bundle_models
          .iter()
          .map(|elem| super::msg::CameraModels::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        local_bundle_poses: msg.local_bundle_poses
          .iter()
          .map(|elem| geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        transform: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Borrowed(&msg.transform)).into_owned(),
        transform_filtered: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Borrowed(&msg.transform_filtered)).into_owned(),
        transform_ground_truth: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Borrowed(&msg.transform_ground_truth)).into_owned(),
        guess: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Borrowed(&msg.guess)).into_owned(),
      type_: msg.type_,
        words_keys: msg.words_keys.as_slice().into(),
        words_values: msg.words_values
          .iter()
          .map(|elem| super::msg::KeyPoint::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        word_matches: msg.word_matches.as_slice().into(),
        word_inliers: msg.word_inliers.as_slice().into(),
        local_map_keys: msg.local_map_keys.as_slice().into(),
        local_map_values: msg.local_map_values
          .iter()
          .map(|elem| super::msg::Point3f::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        local_scan_map: sensor_msgs::msg::PointCloud2::into_rmw_message(std::borrow::Cow::Borrowed(&msg.local_scan_map)).into_owned(),
        ref_corners: msg.ref_corners
          .iter()
          .map(|elem| super::msg::Point2f::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        new_corners: msg.new_corners
          .iter()
          .map(|elem| super::msg::Point2f::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        corner_inliers: msg.corner_inliers.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      lost: msg.lost,
      matches: msg.matches,
      inliers: msg.inliers,
      icp_inliers_ratio: msg.icp_inliers_ratio,
      icp_rotation: msg.icp_rotation,
      icp_translation: msg.icp_translation,
      icp_structural_complexity: msg.icp_structural_complexity,
      icp_structural_distribution: msg.icp_structural_distribution,
      icp_correspondences: msg.icp_correspondences,
      covariance: msg.covariance,
      features: msg.features,
      local_map_size: msg.local_map_size,
      local_scan_map_size: msg.local_scan_map_size,
      local_key_frames: msg.local_key_frames,
      local_bundle_outliers: msg.local_bundle_outliers,
      local_bundle_constraints: msg.local_bundle_constraints,
      local_bundle_time: msg.local_bundle_time,
      local_bundle_avg_inlier_distance: msg.local_bundle_avg_inlier_distance,
      local_bundle_max_key_frames_for_inlier: msg.local_bundle_max_key_frames_for_inlier,
      key_frame_added: msg.key_frame_added,
      time_estimation: msg.time_estimation,
      time_particle_filtering: msg.time_particle_filtering,
      stamp: msg.stamp,
      interval: msg.interval,
      distance_travelled: msg.distance_travelled,
      memory_usage: msg.memory_usage,
      gravity_roll_error: msg.gravity_roll_error,
      gravity_pitch_error: msg.gravity_pitch_error,
      local_bundle_ids: msg.local_bundle_ids.into(),
      local_bundle_models: msg.local_bundle_models
          .into_iter()
          .map(super::msg::CameraModels::from_rmw_message)
          .collect(),
      local_bundle_poses: msg.local_bundle_poses
          .into_iter()
          .map(geometry_msgs::msg::Pose::from_rmw_message)
          .collect(),
      transform: geometry_msgs::msg::Transform::from_rmw_message(msg.transform),
      transform_filtered: geometry_msgs::msg::Transform::from_rmw_message(msg.transform_filtered),
      transform_ground_truth: geometry_msgs::msg::Transform::from_rmw_message(msg.transform_ground_truth),
      guess: geometry_msgs::msg::Transform::from_rmw_message(msg.guess),
      type_: msg.type_,
      words_keys: msg.words_keys.into(),
      words_values: msg.words_values
          .into_iter()
          .map(super::msg::KeyPoint::from_rmw_message)
          .collect(),
      word_matches: msg.word_matches.into(),
      word_inliers: msg.word_inliers.into(),
      local_map_keys: msg.local_map_keys.into(),
      local_map_values: msg.local_map_values
          .into_iter()
          .map(super::msg::Point3f::from_rmw_message)
          .collect(),
      local_scan_map: sensor_msgs::msg::PointCloud2::from_rmw_message(msg.local_scan_map),
      ref_corners: msg.ref_corners
          .into_iter()
          .map(super::msg::Point2f::from_rmw_message)
          .collect(),
      new_corners: msg.new_corners
          .into_iter()
          .map(super::msg::Point2f::from_rmw_message)
          .collect(),
      corner_inliers: msg.corner_inliers.into(),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__Point2f
/// class cv::Point2f
/// {
///     float x;
///     float y;
/// }

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Point2f {

    // This member is not documented.
    #[allow(missing_docs)]
    pub x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub y: f32,

}



impl Default for Point2f {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::Point2f::default())
  }
}

impl rosidl_runtime_rs::Message for Point2f {
  type RmwMsg = super::msg::rmw::Point2f;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        x: msg.x,
        y: msg.y,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      x: msg.x,
      y: msg.y,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      x: msg.x,
      y: msg.y,
    }
  }
}


// Corresponds to rtabmap_msgs__msg__Point3f
/// class cv::Point3f
/// {
///     float x;
///     float y;
///     float z;
/// }

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Point3f {

    // This member is not documented.
    #[allow(missing_docs)]
    pub x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub y: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub z: f32,

}



impl Default for Point3f {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::Point3f::default())
  }
}

impl rosidl_runtime_rs::Message for Point3f {
  type RmwMsg = super::msg::rmw::Point3f;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        x: msg.x,
        y: msg.y,
        z: msg.z,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      x: msg.x,
      y: msg.y,
      z: msg.z,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      x: msg.x,
      y: msg.y,
      z: msg.z,
    }
  }
}


// Corresponds to rtabmap_msgs__msg__Goal

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Goal {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,

    /// Set either node_id or node_label
    pub node_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub node_label: std::string::String,

    /// optional: if not set, the base frame of the robot is used
    pub frame_id: std::string::String,

}



impl Default for Goal {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::Goal::default())
  }
}

impl rosidl_runtime_rs::Message for Goal {
  type RmwMsg = super::msg::rmw::Goal;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        node_id: msg.node_id,
        node_label: msg.node_label.as_str().into(),
        frame_id: msg.frame_id.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      node_id: msg.node_id,
        node_label: msg.node_label.as_str().into(),
        frame_id: msg.frame_id.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      node_id: msg.node_id,
      node_label: msg.node_label.to_string(),
      frame_id: msg.frame_id.to_string(),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__RGBDImage

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RGBDImage {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,

    /// For stereo, rgb corresponds to left camera, and depth the right camera.
    /// camera info
    pub rgb_camera_info: sensor_msgs::msg::CameraInfo,


    // This member is not documented.
    #[allow(missing_docs)]
    pub depth_camera_info: sensor_msgs::msg::CameraInfo,

    /// Raw
    pub rgb: sensor_msgs::msg::Image,


    // This member is not documented.
    #[allow(missing_docs)]
    pub depth: sensor_msgs::msg::Image,

    /// Compressed
    /// rgb_compressed: JPEG or PNG in compressed_image_transport's format (e.g.,
    ///   "bgr8; jpeg compressed bgr8"), readable by the "compressed" image_transport plugin.
    /// depth_compressed: right image (stereo) in compressed_image_transport's format, or depth
    ///   image in compressed_depth_image_transport's format (e.g., "16UC1; compressedDepth png",
    ///   "32FC1; compressedDepth rvl"), readable by the "compressedDepth" image_transport
    ///   plugin (RVL since Jazzy).
    ///   Exception: depth compressed in rtabmap's own format (rtabmap_ros < 0.24, or
    ///   depth_compression_format "legacy", e.g., to keep 32FC1 depth lossless), with format
    ///   "png", "rvl" or "png:<max>:<quantization>" / "rvl:<max>:<quantization>", which
    ///   image_transport plugins cannot read. rtabmap_conversions::uncompressDepthImage()
    ///   decodes every format, and rgbd_split republishes them on a compressedDepth
    ///   image_transport topic.
    pub rgb_compressed: sensor_msgs::msg::CompressedImage,


    // This member is not documented.
    #[allow(missing_docs)]
    pub depth_compressed: sensor_msgs::msg::CompressedImage,

    /// Local features
    pub key_points: Vec<super::msg::KeyPoint>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub points: Vec<super::msg::Point3f>,

    /// compressed descriptors
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub descriptors: Vec<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub global_descriptor: super::msg::GlobalDescriptor,

}



impl Default for RGBDImage {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RGBDImage::default())
  }
}

impl rosidl_runtime_rs::Message for RGBDImage {
  type RmwMsg = super::msg::rmw::RGBDImage;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        rgb_camera_info: sensor_msgs::msg::CameraInfo::into_rmw_message(std::borrow::Cow::Owned(msg.rgb_camera_info)).into_owned(),
        depth_camera_info: sensor_msgs::msg::CameraInfo::into_rmw_message(std::borrow::Cow::Owned(msg.depth_camera_info)).into_owned(),
        rgb: sensor_msgs::msg::Image::into_rmw_message(std::borrow::Cow::Owned(msg.rgb)).into_owned(),
        depth: sensor_msgs::msg::Image::into_rmw_message(std::borrow::Cow::Owned(msg.depth)).into_owned(),
        rgb_compressed: sensor_msgs::msg::CompressedImage::into_rmw_message(std::borrow::Cow::Owned(msg.rgb_compressed)).into_owned(),
        depth_compressed: sensor_msgs::msg::CompressedImage::into_rmw_message(std::borrow::Cow::Owned(msg.depth_compressed)).into_owned(),
        key_points: msg.key_points
          .into_iter()
          .map(|elem| super::msg::KeyPoint::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        points: msg.points
          .into_iter()
          .map(|elem| super::msg::Point3f::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        descriptors: msg.descriptors.as_slice().into(),
        global_descriptor: super::msg::GlobalDescriptor::into_rmw_message(std::borrow::Cow::Owned(msg.global_descriptor)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        rgb_camera_info: sensor_msgs::msg::CameraInfo::into_rmw_message(std::borrow::Cow::Borrowed(&msg.rgb_camera_info)).into_owned(),
        depth_camera_info: sensor_msgs::msg::CameraInfo::into_rmw_message(std::borrow::Cow::Borrowed(&msg.depth_camera_info)).into_owned(),
        rgb: sensor_msgs::msg::Image::into_rmw_message(std::borrow::Cow::Borrowed(&msg.rgb)).into_owned(),
        depth: sensor_msgs::msg::Image::into_rmw_message(std::borrow::Cow::Borrowed(&msg.depth)).into_owned(),
        rgb_compressed: sensor_msgs::msg::CompressedImage::into_rmw_message(std::borrow::Cow::Borrowed(&msg.rgb_compressed)).into_owned(),
        depth_compressed: sensor_msgs::msg::CompressedImage::into_rmw_message(std::borrow::Cow::Borrowed(&msg.depth_compressed)).into_owned(),
        key_points: msg.key_points
          .iter()
          .map(|elem| super::msg::KeyPoint::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        points: msg.points
          .iter()
          .map(|elem| super::msg::Point3f::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        descriptors: msg.descriptors.as_slice().into(),
        global_descriptor: super::msg::GlobalDescriptor::into_rmw_message(std::borrow::Cow::Borrowed(&msg.global_descriptor)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      rgb_camera_info: sensor_msgs::msg::CameraInfo::from_rmw_message(msg.rgb_camera_info),
      depth_camera_info: sensor_msgs::msg::CameraInfo::from_rmw_message(msg.depth_camera_info),
      rgb: sensor_msgs::msg::Image::from_rmw_message(msg.rgb),
      depth: sensor_msgs::msg::Image::from_rmw_message(msg.depth),
      rgb_compressed: sensor_msgs::msg::CompressedImage::from_rmw_message(msg.rgb_compressed),
      depth_compressed: sensor_msgs::msg::CompressedImage::from_rmw_message(msg.depth_compressed),
      key_points: msg.key_points
          .into_iter()
          .map(super::msg::KeyPoint::from_rmw_message)
          .collect(),
      points: msg.points
          .into_iter()
          .map(super::msg::Point3f::from_rmw_message)
          .collect(),
      descriptors: msg.descriptors.into(),
      global_descriptor: super::msg::GlobalDescriptor::from_rmw_message(msg.global_descriptor),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__RGBDImages

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RGBDImages {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,


    // This member is not documented.
    #[allow(missing_docs)]
    pub rgbd_images: Vec<super::msg::RGBDImage>,

}



impl Default for RGBDImages {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RGBDImages::default())
  }
}

impl rosidl_runtime_rs::Message for RGBDImages {
  type RmwMsg = super::msg::rmw::RGBDImages;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        rgbd_images: msg.rgbd_images
          .into_iter()
          .map(|elem| super::msg::RGBDImage::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        rgbd_images: msg.rgbd_images
          .iter()
          .map(|elem| super::msg::RGBDImage::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      rgbd_images: msg.rgbd_images
          .into_iter()
          .map(super::msg::RGBDImage::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__UserData

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct UserData {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,

    /// OpenCV matrix containing the user data. A matrix of type CV_8UC1
    /// with 1 row is considered to be compressed (with rtabmap::compressData() method).
    /// If you have one dimension unsigned 8 bits uncompressed data, make sure to transpose it
    /// (to have multiple rows instead of multiple columns) in order to be detected as
    /// not compressed.
    pub rows: u32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub cols: u32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub type_: u32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub data: Vec<u8>,

}



impl Default for UserData {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::UserData::default())
  }
}

impl rosidl_runtime_rs::Message for UserData {
  type RmwMsg = super::msg::rmw::UserData;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        rows: msg.rows,
        cols: msg.cols,
        type_: msg.type_,
        data: msg.data.as_slice().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      rows: msg.rows,
      cols: msg.cols,
      type_: msg.type_,
        data: msg.data.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      rows: msg.rows,
      cols: msg.cols,
      type_: msg.type_,
      data: msg.data.into(),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__GPS

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GPS {
    /// in seconds
    pub stamp: f64,

    /// DD format
    pub longitude: f64,

    /// DD format
    pub latitude: f64,

    /// in meters
    pub altitude: f64,

    /// in meters
    pub error: f64,

    /// North 0->360 deg
    pub bearing: f64,

}



impl Default for GPS {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::GPS::default())
  }
}

impl rosidl_runtime_rs::Message for GPS {
  type RmwMsg = super::msg::rmw::GPS;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: msg.stamp,
        longitude: msg.longitude,
        latitude: msg.latitude,
        altitude: msg.altitude,
        error: msg.error,
        bearing: msg.bearing,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      stamp: msg.stamp,
      longitude: msg.longitude,
      latitude: msg.latitude,
      altitude: msg.altitude,
      error: msg.error,
      bearing: msg.bearing,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      stamp: msg.stamp,
      longitude: msg.longitude,
      latitude: msg.latitude,
      altitude: msg.altitude,
      error: msg.error,
      bearing: msg.bearing,
    }
  }
}


// Corresponds to rtabmap_msgs__msg__Path

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Path {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,


    // This member is not documented.
    #[allow(missing_docs)]
    pub node_ids: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub poses: Vec<geometry_msgs::msg::Pose>,

}



impl Default for Path {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::Path::default())
  }
}

impl rosidl_runtime_rs::Message for Path {
  type RmwMsg = super::msg::rmw::Path;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        node_ids: msg.node_ids.as_slice().into(),
        poses: msg.poses
          .into_iter()
          .map(|elem| geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        node_ids: msg.node_ids.as_slice().into(),
        poses: msg.poses
          .iter()
          .map(|elem| geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      node_ids: msg.node_ids.into(),
      poses: msg.poses
          .into_iter()
          .map(geometry_msgs::msg::Pose::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__EnvSensor

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct EnvSensor {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,


    // This member is not documented.
    #[allow(missing_docs)]
    pub type_: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub value: f64,

}

impl EnvSensor {
    /// Environmental sensor
    /// built-in types
    pub const TYPE_UNDEFINED: i32 = 0;

    /// dBm
    pub const TYPE_WIFI_SIGNAL_STRENGTH: i32 = 1;

    /// Celcius
    pub const TYPE_AMBIENT_TEMPERATURE: i32 = 2;

    /// hPa
    pub const TYPE_AMBIENT_AIR_PRESSURE: i32 = 3;

    /// lx
    pub const TYPE_AMBIENT_LIGHT: i32 = 4;

    /// %
    pub const TYPE_AMBIENT_RELATIVE_HUMIDITY: i32 = 5;

    /// user types
    pub const TYPE_CUSTOM1: i32 = 100;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TYPE_CUSTOM2: i32 = 101;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TYPE_CUSTOM3: i32 = 102;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TYPE_CUSTOM4: i32 = 103;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TYPE_CUSTOM5: i32 = 104;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TYPE_CUSTOM6: i32 = 105;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TYPE_CUSTOM7: i32 = 106;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TYPE_CUSTOM8: i32 = 107;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TYPE_CUSTOM9: i32 = 108;

}


impl Default for EnvSensor {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::EnvSensor::default())
  }
}

impl rosidl_runtime_rs::Message for EnvSensor {
  type RmwMsg = super::msg::rmw::EnvSensor;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        type_: msg.type_,
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      type_: msg.type_,
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      type_: msg.type_,
      value: msg.value,
    }
  }
}


// Corresponds to rtabmap_msgs__msg__CameraModel

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CameraModel {

    // This member is not documented.
    #[allow(missing_docs)]
    pub camera_info: sensor_msgs::msg::CameraInfo,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_transform: geometry_msgs::msg::Transform,

}



impl Default for CameraModel {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CameraModel::default())
  }
}

impl rosidl_runtime_rs::Message for CameraModel {
  type RmwMsg = super::msg::rmw::CameraModel;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        camera_info: sensor_msgs::msg::CameraInfo::into_rmw_message(std::borrow::Cow::Owned(msg.camera_info)).into_owned(),
        local_transform: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Owned(msg.local_transform)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        camera_info: sensor_msgs::msg::CameraInfo::into_rmw_message(std::borrow::Cow::Borrowed(&msg.camera_info)).into_owned(),
        local_transform: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Borrowed(&msg.local_transform)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      camera_info: sensor_msgs::msg::CameraInfo::from_rmw_message(msg.camera_info),
      local_transform: geometry_msgs::msg::Transform::from_rmw_message(msg.local_transform),
    }
  }
}


// Corresponds to rtabmap_msgs__msg__CameraModels

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CameraModels {

    // This member is not documented.
    #[allow(missing_docs)]
    pub models: Vec<super::msg::CameraModel>,

}



impl Default for CameraModels {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CameraModels::default())
  }
}

impl rosidl_runtime_rs::Message for CameraModels {
  type RmwMsg = super::msg::rmw::CameraModels;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        models: msg.models
          .into_iter()
          .map(|elem| super::msg::CameraModel::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        models: msg.models
          .iter()
          .map(|elem| super::msg::CameraModel::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      models: msg.models
          .into_iter()
          .map(super::msg::CameraModel::from_rmw_message)
          .collect(),
    }
  }
}


