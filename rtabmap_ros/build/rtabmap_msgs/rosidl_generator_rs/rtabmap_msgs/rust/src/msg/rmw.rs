#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Info() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__Info__init(msg: *mut Info) -> bool;
    fn rtabmap_msgs__msg__Info__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Info>, size: usize) -> bool;
    fn rtabmap_msgs__msg__Info__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Info>);
    fn rtabmap_msgs__msg__Info__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Info>, out_seq: *mut rosidl_runtime_rs::Sequence<Info>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__Info
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Info {
    /// RTAB-Map info with statistics
    pub header: std_msgs::msg::rmw::Header,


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
    pub loop_closure_transform: geometry_msgs::msg::rmw::Transform,

    /// For statistics...
    ///
    /// State (node IDs) of the current Working Memory (including STM)
    pub wm_state: rosidl_runtime_rs::Sequence<i32>,

    /// std::map<int, float> posterior;
    pub posterior_keys: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub posterior_values: rosidl_runtime_rs::Sequence<f32>,

    /// std::map<int, float> likelihood;
    pub likelihood_keys: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub likelihood_values: rosidl_runtime_rs::Sequence<f32>,

    /// std::map<int, float> raw_likelihood;
    pub raw_likelihood_keys: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub raw_likelihood_values: rosidl_runtime_rs::Sequence<f32>,

    /// std::map<int, int> weights;
    pub weights_keys: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub weights_values: rosidl_runtime_rs::Sequence<i32>,

    /// std::map<int, std::string> labels;
    pub labels_keys: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub labels_values: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,

    /// std::map<std::string, float> stats
    pub stats_keys: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stats_values: rosidl_runtime_rs::Sequence<f32>,

    /// std::vector<int> local_path
    pub local_path: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub current_goal_id: i32,

    /// std::vector<int> odomCache
    pub odom_cache: super::super::msg::rmw::MapGraph,

}



impl Default for Info {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__Info__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__Info__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Info {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Info__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Info__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Info__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Info {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Info where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/Info";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Info() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__KeyPoint() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__KeyPoint__init(msg: *mut KeyPoint) -> bool;
    fn rtabmap_msgs__msg__KeyPoint__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<KeyPoint>, size: usize) -> bool;
    fn rtabmap_msgs__msg__KeyPoint__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<KeyPoint>);
    fn rtabmap_msgs__msg__KeyPoint__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<KeyPoint>, out_seq: *mut rosidl_runtime_rs::Sequence<KeyPoint>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__KeyPoint
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// class cv::KeyPoint
/// {
///     Point2f pt;
///     float size;
///     float angle;
///     float response;
///     int octave;
///     int class_id;
/// }

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct KeyPoint {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pt: super::super::msg::rmw::Point2f,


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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__KeyPoint__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__KeyPoint__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for KeyPoint {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__KeyPoint__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__KeyPoint__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__KeyPoint__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for KeyPoint {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for KeyPoint where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/KeyPoint";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__KeyPoint() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__GlobalDescriptor() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__GlobalDescriptor__init(msg: *mut GlobalDescriptor) -> bool;
    fn rtabmap_msgs__msg__GlobalDescriptor__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GlobalDescriptor>, size: usize) -> bool;
    fn rtabmap_msgs__msg__GlobalDescriptor__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GlobalDescriptor>);
    fn rtabmap_msgs__msg__GlobalDescriptor__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GlobalDescriptor>, out_seq: *mut rosidl_runtime_rs::Sequence<GlobalDescriptor>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__GlobalDescriptor
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GlobalDescriptor {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,

    /// compressed global descriptor
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub type_: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub info: rosidl_runtime_rs::Sequence<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub data: rosidl_runtime_rs::Sequence<u8>,

}



impl Default for GlobalDescriptor {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__GlobalDescriptor__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__GlobalDescriptor__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GlobalDescriptor {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__GlobalDescriptor__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__GlobalDescriptor__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__GlobalDescriptor__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GlobalDescriptor {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GlobalDescriptor where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/GlobalDescriptor";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__GlobalDescriptor() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__ScanDescriptor() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__ScanDescriptor__init(msg: *mut ScanDescriptor) -> bool;
    fn rtabmap_msgs__msg__ScanDescriptor__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ScanDescriptor>, size: usize) -> bool;
    fn rtabmap_msgs__msg__ScanDescriptor__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ScanDescriptor>);
    fn rtabmap_msgs__msg__ScanDescriptor__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ScanDescriptor>, out_seq: *mut rosidl_runtime_rs::Sequence<ScanDescriptor>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__ScanDescriptor
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ScanDescriptor {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,

    /// scan or scan_cloud is set
    pub scan: sensor_msgs::msg::rmw::LaserScan,


    // This member is not documented.
    #[allow(missing_docs)]
    pub scan_cloud: sensor_msgs::msg::rmw::PointCloud2,


    // This member is not documented.
    #[allow(missing_docs)]
    pub global_descriptor: super::super::msg::rmw::GlobalDescriptor,

}



impl Default for ScanDescriptor {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__ScanDescriptor__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__ScanDescriptor__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ScanDescriptor {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__ScanDescriptor__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__ScanDescriptor__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__ScanDescriptor__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ScanDescriptor {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ScanDescriptor where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/ScanDescriptor";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__ScanDescriptor() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__MapData() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__MapData__init(msg: *mut MapData) -> bool;
    fn rtabmap_msgs__msg__MapData__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MapData>, size: usize) -> bool;
    fn rtabmap_msgs__msg__MapData__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MapData>);
    fn rtabmap_msgs__msg__MapData__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MapData>, out_seq: *mut rosidl_runtime_rs::Sequence<MapData>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__MapData
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MapData {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,

    /// Optimized graph
    pub graph: super::super::msg::rmw::MapGraph,

    /// Graph data
    pub nodes: rosidl_runtime_rs::Sequence<super::super::msg::rmw::Node>,

}



impl Default for MapData {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__MapData__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__MapData__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MapData {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__MapData__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__MapData__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__MapData__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MapData {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MapData where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/MapData";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__MapData() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__MapGraph() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__MapGraph__init(msg: *mut MapGraph) -> bool;
    fn rtabmap_msgs__msg__MapGraph__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MapGraph>, size: usize) -> bool;
    fn rtabmap_msgs__msg__MapGraph__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MapGraph>);
    fn rtabmap_msgs__msg__MapGraph__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MapGraph>, out_seq: *mut rosidl_runtime_rs::Sequence<MapGraph>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__MapGraph
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MapGraph {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,

    /// /map to /odom transform
    /// Always identity when the graph is optimized from the latest pose.
    pub map_to_odom: geometry_msgs::msg::rmw::Transform,

    /// The poses
    pub poses_id: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub poses: rosidl_runtime_rs::Sequence<geometry_msgs::msg::rmw::Pose>,

    /// The links
    pub links: rosidl_runtime_rs::Sequence<super::super::msg::rmw::Link>,

}



impl Default for MapGraph {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__MapGraph__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__MapGraph__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MapGraph {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__MapGraph__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__MapGraph__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__MapGraph__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MapGraph {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MapGraph where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/MapGraph";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__MapGraph() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Node() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__Node__init(msg: *mut Node) -> bool;
    fn rtabmap_msgs__msg__Node__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Node>, size: usize) -> bool;
    fn rtabmap_msgs__msg__Node__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Node>);
    fn rtabmap_msgs__msg__Node__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Node>, out_seq: *mut rosidl_runtime_rs::Sequence<Node>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__Node
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// class rtabmap::Signature

#[repr(C)]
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
    pub label: rosidl_runtime_rs::String,

    /// Pose from odometry not corrected
    pub pose: geometry_msgs::msg::rmw::Pose,

    /// std::multimap<wordId, index>
    /// std::vector<cv::Keypoint>
    /// std::vector<cv::Point3f>
    pub word_id_keys: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub word_id_values: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub word_kpts: rosidl_runtime_rs::Sequence<super::super::msg::rmw::KeyPoint>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub word_pts: rosidl_runtime_rs::Sequence<super::super::msg::rmw::Point3f>,

    /// compressed descriptors
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub word_descriptors: rosidl_runtime_rs::Sequence<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub data: super::super::msg::rmw::SensorData,

}



impl Default for Node {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__Node__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__Node__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Node {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Node__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Node__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Node__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Node {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Node where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/Node";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Node() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__SensorData() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__SensorData__init(msg: *mut SensorData) -> bool;
    fn rtabmap_msgs__msg__SensorData__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SensorData>, size: usize) -> bool;
    fn rtabmap_msgs__msg__SensorData__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SensorData>);
    fn rtabmap_msgs__msg__SensorData__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SensorData>, out_seq: *mut rosidl_runtime_rs::Sequence<SensorData>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__SensorData
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// class rtabmap::SensorData

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SensorData {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,

    /// For RGB-D, left corresponds to rgb camera, and right corresponds to depth camera.
    /// Raw images
    pub left: sensor_msgs::msg::rmw::Image,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right: sensor_msgs::msg::rmw::Image,

    /// Compressed images
    /// use rtabmap::uncompressImage() from "rtabmap/core/Compression.h"
    /// right_compressed holds a depth image in rtabmap's format (see Mem/DepthCompressionFormat),
    /// not readable by image_transport plugins: see
    /// rtabmap_conversions::rtabmapToCompressedDepthTransport() to convert it without
    /// decompression to compressed_depth_image_transport's format.
    pub left_compressed: rosidl_runtime_rs::Sequence<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_compressed: rosidl_runtime_rs::Sequence<u8>,

    /// Camera info
    pub left_camera_info: rosidl_runtime_rs::Sequence<sensor_msgs::msg::rmw::CameraInfo>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_camera_info: rosidl_runtime_rs::Sequence<sensor_msgs::msg::rmw::CameraInfo>,

    /// Transform from base frame to camera frame
    pub local_transform: rosidl_runtime_rs::Sequence<geometry_msgs::msg::rmw::Transform>,

    /// raw 2d or 3D laser scan
    pub laser_scan: sensor_msgs::msg::rmw::PointCloud2,

    /// compressed 2D or 3D laser scan
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub laser_scan_compressed: rosidl_runtime_rs::Sequence<u8>,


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
    pub laser_scan_local_transform: geometry_msgs::msg::rmw::Transform,

    /// compressed user data
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub user_data: rosidl_runtime_rs::Sequence<u8>,

    /// compressed occupancy grid
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub grid_ground: rosidl_runtime_rs::Sequence<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub grid_obstacles: rosidl_runtime_rs::Sequence<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub grid_empty_cells: rosidl_runtime_rs::Sequence<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub grid_cell_size: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub grid_view_point: super::super::msg::rmw::Point3f,

    /// Local features
    pub key_points: rosidl_runtime_rs::Sequence<super::super::msg::rmw::KeyPoint>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub points: rosidl_runtime_rs::Sequence<super::super::msg::rmw::Point3f>,

    /// compressed descriptors
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub descriptors: rosidl_runtime_rs::Sequence<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub global_descriptors: rosidl_runtime_rs::Sequence<super::super::msg::rmw::GlobalDescriptor>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub env_sensors: rosidl_runtime_rs::Sequence<super::super::msg::rmw::EnvSensor>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub imu: sensor_msgs::msg::rmw::Imu,


    // This member is not documented.
    #[allow(missing_docs)]
    pub imu_local_transform: geometry_msgs::msg::rmw::Transform,


    // This member is not documented.
    #[allow(missing_docs)]
    pub landmarks: rosidl_runtime_rs::Sequence<super::super::msg::rmw::LandmarkDetection>,

    /// Ground truth
    pub ground_truth_pose: geometry_msgs::msg::rmw::Pose,

    /// GPS
    pub gps: super::super::msg::rmw::GPS,

}



impl Default for SensorData {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__SensorData__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__SensorData__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SensorData {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__SensorData__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__SensorData__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__SensorData__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SensorData {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SensorData where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/SensorData";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__SensorData() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Link() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__Link__init(msg: *mut Link) -> bool;
    fn rtabmap_msgs__msg__Link__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Link>, size: usize) -> bool;
    fn rtabmap_msgs__msg__Link__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Link>);
    fn rtabmap_msgs__msg__Link__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Link>, out_seq: *mut rosidl_runtime_rs::Sequence<Link>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__Link
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// class rtabmap::Link
/// {
///    int from;
///    int to;
///    Type type;
///    Transform transform;
///    cv::Mat(6,6,CV_64FC1) information;
/// }

#[repr(C)]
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
    pub transform: geometry_msgs::msg::rmw::Transform,


    // This member is not documented.
    #[allow(missing_docs)]
    #[cfg_attr(feature = "serde", serde(with = "serde_big_array::BigArray"))]
    pub information: [f64; 36],

}



impl Default for Link {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__Link__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__Link__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Link {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Link__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Link__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Link__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Link {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Link where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/Link";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Link() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__LandmarkDetection() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__LandmarkDetection__init(msg: *mut LandmarkDetection) -> bool;
    fn rtabmap_msgs__msg__LandmarkDetection__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<LandmarkDetection>, size: usize) -> bool;
    fn rtabmap_msgs__msg__LandmarkDetection__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<LandmarkDetection>);
    fn rtabmap_msgs__msg__LandmarkDetection__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<LandmarkDetection>, out_seq: *mut rosidl_runtime_rs::Sequence<LandmarkDetection>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__LandmarkDetection
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LandmarkDetection {
    /// header.stamp: the timestamp of the detection (e.g. image timestamp)
    /// header.frame_id: the base frame of pose (e.g., camera optical frame)
    pub header: std_msgs::msg::rmw::Header,

    /// Landmark's frame id
    pub landmark_frame_id: rosidl_runtime_rs::String,

    /// Landmark's unique ID: should be >0
    pub id: i32,

    /// Size in meters of the landmark/tag (optional, set 0 to not use it).
    pub size: f32,

    /// Pose of the landmark in header.frame_id frame.
    /// If covariance is unknown, keep it as null matrix.
    /// rtabmap_slam/rtabmap's landmark_angular_variance and
    /// landmark_linear_variance parameters can be used
    /// for convenience if covariance is null.
    pub pose: geometry_msgs::msg::rmw::PoseWithCovariance,

}



impl Default for LandmarkDetection {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__LandmarkDetection__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__LandmarkDetection__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for LandmarkDetection {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__LandmarkDetection__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__LandmarkDetection__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__LandmarkDetection__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for LandmarkDetection {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for LandmarkDetection where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/LandmarkDetection";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__LandmarkDetection() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__LandmarkDetections() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__LandmarkDetections__init(msg: *mut LandmarkDetections) -> bool;
    fn rtabmap_msgs__msg__LandmarkDetections__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<LandmarkDetections>, size: usize) -> bool;
    fn rtabmap_msgs__msg__LandmarkDetections__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<LandmarkDetections>);
    fn rtabmap_msgs__msg__LandmarkDetections__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<LandmarkDetections>, out_seq: *mut rosidl_runtime_rs::Sequence<LandmarkDetections>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__LandmarkDetections
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LandmarkDetections {
    /// header.stamp: the timestamp of the detection (e.g. image timestamp)
    /// header.frame_id: the base frame of pose (e.g., camera optical frame)
    pub header: std_msgs::msg::rmw::Header,


    // This member is not documented.
    #[allow(missing_docs)]
    pub landmarks: rosidl_runtime_rs::Sequence<super::super::msg::rmw::LandmarkDetection>,

}



impl Default for LandmarkDetections {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__LandmarkDetections__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__LandmarkDetections__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for LandmarkDetections {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__LandmarkDetections__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__LandmarkDetections__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__LandmarkDetections__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for LandmarkDetections {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for LandmarkDetections where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/LandmarkDetections";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__LandmarkDetections() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__OdomInfo() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__OdomInfo__init(msg: *mut OdomInfo) -> bool;
    fn rtabmap_msgs__msg__OdomInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<OdomInfo>, size: usize) -> bool;
    fn rtabmap_msgs__msg__OdomInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<OdomInfo>);
    fn rtabmap_msgs__msg__OdomInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<OdomInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<OdomInfo>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__OdomInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct OdomInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,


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
    pub local_bundle_ids: rosidl_runtime_rs::Sequence<i32>,

    /// Local bundle camera models
    pub local_bundle_models: rosidl_runtime_rs::Sequence<super::super::msg::rmw::CameraModels>,

    /// Local bundle camera poses
    pub local_bundle_poses: rosidl_runtime_rs::Sequence<geometry_msgs::msg::rmw::Pose>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub transform: geometry_msgs::msg::rmw::Transform,


    // This member is not documented.
    #[allow(missing_docs)]
    pub transform_filtered: geometry_msgs::msg::rmw::Transform,


    // This member is not documented.
    #[allow(missing_docs)]
    pub transform_ground_truth: geometry_msgs::msg::rmw::Transform,


    // This member is not documented.
    #[allow(missing_docs)]
    pub guess: geometry_msgs::msg::rmw::Transform,

    /// 0=F2M, 1=F2F
    pub type_: i32,

    /// F2M odometry
    ///   std::multimap<int, cv::KeyPoint> words;
    ///   std::vector<int> wordMatches;
    ///   std::vector<int> wordInliers;
    pub words_keys: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub words_values: rosidl_runtime_rs::Sequence<super::super::msg::rmw::KeyPoint>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub word_matches: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub word_inliers: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_map_keys: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_map_values: rosidl_runtime_rs::Sequence<super::super::msg::rmw::Point3f>,

    /// local scan map data
    pub local_scan_map: sensor_msgs::msg::rmw::PointCloud2,

    /// F2F odometry
    ///   std::vector<cv::Point2f> ref_corners;
    ///   std::vector<cv::Point2f> new_corners;
    ///   std::vector<int> corner_inliers;
    pub ref_corners: rosidl_runtime_rs::Sequence<super::super::msg::rmw::Point2f>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub new_corners: rosidl_runtime_rs::Sequence<super::super::msg::rmw::Point2f>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub corner_inliers: rosidl_runtime_rs::Sequence<i32>,

}



impl Default for OdomInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__OdomInfo__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__OdomInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for OdomInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__OdomInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__OdomInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__OdomInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for OdomInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for OdomInfo where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/OdomInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__OdomInfo() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Point2f() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__Point2f__init(msg: *mut Point2f) -> bool;
    fn rtabmap_msgs__msg__Point2f__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Point2f>, size: usize) -> bool;
    fn rtabmap_msgs__msg__Point2f__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Point2f>);
    fn rtabmap_msgs__msg__Point2f__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Point2f>, out_seq: *mut rosidl_runtime_rs::Sequence<Point2f>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__Point2f
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// class cv::Point2f
/// {
///     float x;
///     float y;
/// }

#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__Point2f__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__Point2f__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Point2f {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Point2f__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Point2f__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Point2f__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Point2f {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Point2f where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/Point2f";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Point2f() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Point3f() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__Point3f__init(msg: *mut Point3f) -> bool;
    fn rtabmap_msgs__msg__Point3f__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Point3f>, size: usize) -> bool;
    fn rtabmap_msgs__msg__Point3f__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Point3f>);
    fn rtabmap_msgs__msg__Point3f__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Point3f>, out_seq: *mut rosidl_runtime_rs::Sequence<Point3f>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__Point3f
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// class cv::Point3f
/// {
///     float x;
///     float y;
///     float z;
/// }

#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__Point3f__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__Point3f__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Point3f {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Point3f__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Point3f__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Point3f__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Point3f {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Point3f where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/Point3f";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Point3f() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Goal() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__Goal__init(msg: *mut Goal) -> bool;
    fn rtabmap_msgs__msg__Goal__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Goal>, size: usize) -> bool;
    fn rtabmap_msgs__msg__Goal__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Goal>);
    fn rtabmap_msgs__msg__Goal__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Goal>, out_seq: *mut rosidl_runtime_rs::Sequence<Goal>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__Goal
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Goal {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,

    /// Set either node_id or node_label
    pub node_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub node_label: rosidl_runtime_rs::String,

    /// optional: if not set, the base frame of the robot is used
    pub frame_id: rosidl_runtime_rs::String,

}



impl Default for Goal {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__Goal__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__Goal__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Goal {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Goal__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Goal__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Goal__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Goal {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Goal where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/Goal";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Goal() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__RGBDImage() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__RGBDImage__init(msg: *mut RGBDImage) -> bool;
    fn rtabmap_msgs__msg__RGBDImage__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RGBDImage>, size: usize) -> bool;
    fn rtabmap_msgs__msg__RGBDImage__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RGBDImage>);
    fn rtabmap_msgs__msg__RGBDImage__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RGBDImage>, out_seq: *mut rosidl_runtime_rs::Sequence<RGBDImage>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__RGBDImage
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RGBDImage {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,

    /// For stereo, rgb corresponds to left camera, and depth the right camera.
    /// camera info
    pub rgb_camera_info: sensor_msgs::msg::rmw::CameraInfo,


    // This member is not documented.
    #[allow(missing_docs)]
    pub depth_camera_info: sensor_msgs::msg::rmw::CameraInfo,

    /// Raw
    pub rgb: sensor_msgs::msg::rmw::Image,


    // This member is not documented.
    #[allow(missing_docs)]
    pub depth: sensor_msgs::msg::rmw::Image,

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
    pub rgb_compressed: sensor_msgs::msg::rmw::CompressedImage,


    // This member is not documented.
    #[allow(missing_docs)]
    pub depth_compressed: sensor_msgs::msg::rmw::CompressedImage,

    /// Local features
    pub key_points: rosidl_runtime_rs::Sequence<super::super::msg::rmw::KeyPoint>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub points: rosidl_runtime_rs::Sequence<super::super::msg::rmw::Point3f>,

    /// compressed descriptors
    /// use rtabmap::uncompressData() from "rtabmap/core/Compression.h"
    pub descriptors: rosidl_runtime_rs::Sequence<u8>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub global_descriptor: super::super::msg::rmw::GlobalDescriptor,

}



impl Default for RGBDImage {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__RGBDImage__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__RGBDImage__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RGBDImage {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__RGBDImage__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__RGBDImage__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__RGBDImage__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RGBDImage {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RGBDImage where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/RGBDImage";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__RGBDImage() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__RGBDImages() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__RGBDImages__init(msg: *mut RGBDImages) -> bool;
    fn rtabmap_msgs__msg__RGBDImages__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RGBDImages>, size: usize) -> bool;
    fn rtabmap_msgs__msg__RGBDImages__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RGBDImages>);
    fn rtabmap_msgs__msg__RGBDImages__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RGBDImages>, out_seq: *mut rosidl_runtime_rs::Sequence<RGBDImages>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__RGBDImages
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RGBDImages {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,


    // This member is not documented.
    #[allow(missing_docs)]
    pub rgbd_images: rosidl_runtime_rs::Sequence<super::super::msg::rmw::RGBDImage>,

}



impl Default for RGBDImages {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__RGBDImages__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__RGBDImages__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RGBDImages {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__RGBDImages__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__RGBDImages__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__RGBDImages__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RGBDImages {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RGBDImages where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/RGBDImages";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__RGBDImages() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__UserData() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__UserData__init(msg: *mut UserData) -> bool;
    fn rtabmap_msgs__msg__UserData__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<UserData>, size: usize) -> bool;
    fn rtabmap_msgs__msg__UserData__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<UserData>);
    fn rtabmap_msgs__msg__UserData__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<UserData>, out_seq: *mut rosidl_runtime_rs::Sequence<UserData>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__UserData
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct UserData {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,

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
    pub data: rosidl_runtime_rs::Sequence<u8>,

}



impl Default for UserData {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__UserData__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__UserData__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for UserData {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__UserData__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__UserData__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__UserData__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for UserData {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for UserData where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/UserData";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__UserData() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__GPS() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__GPS__init(msg: *mut GPS) -> bool;
    fn rtabmap_msgs__msg__GPS__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GPS>, size: usize) -> bool;
    fn rtabmap_msgs__msg__GPS__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GPS>);
    fn rtabmap_msgs__msg__GPS__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GPS>, out_seq: *mut rosidl_runtime_rs::Sequence<GPS>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__GPS
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__GPS__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__GPS__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GPS {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__GPS__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__GPS__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__GPS__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GPS {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GPS where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/GPS";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__GPS() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Path() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__Path__init(msg: *mut Path) -> bool;
    fn rtabmap_msgs__msg__Path__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Path>, size: usize) -> bool;
    fn rtabmap_msgs__msg__Path__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Path>);
    fn rtabmap_msgs__msg__Path__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Path>, out_seq: *mut rosidl_runtime_rs::Sequence<Path>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__Path
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Path {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,


    // This member is not documented.
    #[allow(missing_docs)]
    pub node_ids: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub poses: rosidl_runtime_rs::Sequence<geometry_msgs::msg::rmw::Pose>,

}



impl Default for Path {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__Path__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__Path__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Path {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Path__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Path__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__Path__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Path {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Path where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/Path";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__Path() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__EnvSensor() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__EnvSensor__init(msg: *mut EnvSensor) -> bool;
    fn rtabmap_msgs__msg__EnvSensor__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<EnvSensor>, size: usize) -> bool;
    fn rtabmap_msgs__msg__EnvSensor__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<EnvSensor>);
    fn rtabmap_msgs__msg__EnvSensor__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<EnvSensor>, out_seq: *mut rosidl_runtime_rs::Sequence<EnvSensor>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__EnvSensor
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct EnvSensor {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,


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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__EnvSensor__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__EnvSensor__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for EnvSensor {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__EnvSensor__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__EnvSensor__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__EnvSensor__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for EnvSensor {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for EnvSensor where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/EnvSensor";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__EnvSensor() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__CameraModel() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__CameraModel__init(msg: *mut CameraModel) -> bool;
    fn rtabmap_msgs__msg__CameraModel__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CameraModel>, size: usize) -> bool;
    fn rtabmap_msgs__msg__CameraModel__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CameraModel>);
    fn rtabmap_msgs__msg__CameraModel__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CameraModel>, out_seq: *mut rosidl_runtime_rs::Sequence<CameraModel>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__CameraModel
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CameraModel {

    // This member is not documented.
    #[allow(missing_docs)]
    pub camera_info: sensor_msgs::msg::rmw::CameraInfo,


    // This member is not documented.
    #[allow(missing_docs)]
    pub local_transform: geometry_msgs::msg::rmw::Transform,

}



impl Default for CameraModel {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__CameraModel__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__CameraModel__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CameraModel {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__CameraModel__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__CameraModel__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__CameraModel__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CameraModel {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CameraModel where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/CameraModel";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__CameraModel() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__CameraModels() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__msg__CameraModels__init(msg: *mut CameraModels) -> bool;
    fn rtabmap_msgs__msg__CameraModels__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CameraModels>, size: usize) -> bool;
    fn rtabmap_msgs__msg__CameraModels__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CameraModels>);
    fn rtabmap_msgs__msg__CameraModels__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CameraModels>, out_seq: *mut rosidl_runtime_rs::Sequence<CameraModels>) -> bool;
}

// Corresponds to rtabmap_msgs__msg__CameraModels
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CameraModels {

    // This member is not documented.
    #[allow(missing_docs)]
    pub models: rosidl_runtime_rs::Sequence<super::super::msg::rmw::CameraModel>,

}



impl Default for CameraModels {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__msg__CameraModels__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__msg__CameraModels__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CameraModels {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__CameraModels__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__CameraModels__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__msg__CameraModels__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CameraModels {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CameraModels where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/msg/CameraModels";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__msg__CameraModels() }
  }
}


