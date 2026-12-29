#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetMap_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__GetMap_Request__init(msg: *mut GetMap_Request) -> bool;
    fn rtabmap_msgs__srv__GetMap_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMap_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__GetMap_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMap_Request>);
    fn rtabmap_msgs__srv__GetMap_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMap_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMap_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__GetMap_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__GetMap_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__GetMap_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMap_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetMap_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetMap_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetMap_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMap_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMap_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/GetMap_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetMap_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetMap_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__GetMap_Response__init(msg: *mut GetMap_Response) -> bool;
    fn rtabmap_msgs__srv__GetMap_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMap_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__GetMap_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMap_Response>);
    fn rtabmap_msgs__srv__GetMap_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMap_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMap_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__GetMap_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMap_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub data: super::super::msg::rmw::MapData,

}



impl Default for GetMap_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__GetMap_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__GetMap_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMap_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetMap_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetMap_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetMap_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMap_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMap_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/GetMap_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetMap_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetMap2_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__GetMap2_Request__init(msg: *mut GetMap2_Request) -> bool;
    fn rtabmap_msgs__srv__GetMap2_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMap2_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__GetMap2_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMap2_Request>);
    fn rtabmap_msgs__srv__GetMap2_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMap2_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMap2_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__GetMap2_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__GetMap2_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__GetMap2_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMap2_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetMap2_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetMap2_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetMap2_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMap2_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMap2_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/GetMap2_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetMap2_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetMap2_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__GetMap2_Response__init(msg: *mut GetMap2_Response) -> bool;
    fn rtabmap_msgs__srv__GetMap2_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMap2_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__GetMap2_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMap2_Response>);
    fn rtabmap_msgs__srv__GetMap2_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMap2_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMap2_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__GetMap2_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMap2_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub data: super::super::msg::rmw::MapData,

}



impl Default for GetMap2_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__GetMap2_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__GetMap2_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMap2_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetMap2_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetMap2_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetMap2_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMap2_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMap2_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/GetMap2_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetMap2_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__ListLabels_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__ListLabels_Request__init(msg: *mut ListLabels_Request) -> bool;
    fn rtabmap_msgs__srv__ListLabels_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ListLabels_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__ListLabels_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ListLabels_Request>);
    fn rtabmap_msgs__srv__ListLabels_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ListLabels_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<ListLabels_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__ListLabels_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ListLabels_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for ListLabels_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__ListLabels_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__ListLabels_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ListLabels_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__ListLabels_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__ListLabels_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__ListLabels_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ListLabels_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ListLabels_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/ListLabels_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__ListLabels_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__ListLabels_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__ListLabels_Response__init(msg: *mut ListLabels_Response) -> bool;
    fn rtabmap_msgs__srv__ListLabels_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ListLabels_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__ListLabels_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ListLabels_Response>);
    fn rtabmap_msgs__srv__ListLabels_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ListLabels_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<ListLabels_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__ListLabels_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ListLabels_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub ids: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub labels: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,

}



impl Default for ListLabels_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__ListLabels_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__ListLabels_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ListLabels_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__ListLabels_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__ListLabels_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__ListLabels_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ListLabels_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ListLabels_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/ListLabels_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__ListLabels_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__PublishMap_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__PublishMap_Request__init(msg: *mut PublishMap_Request) -> bool;
    fn rtabmap_msgs__srv__PublishMap_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PublishMap_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__PublishMap_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PublishMap_Request>);
    fn rtabmap_msgs__srv__PublishMap_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PublishMap_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<PublishMap_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__PublishMap_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__PublishMap_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__PublishMap_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PublishMap_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__PublishMap_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__PublishMap_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__PublishMap_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PublishMap_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PublishMap_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/PublishMap_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__PublishMap_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__PublishMap_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__PublishMap_Response__init(msg: *mut PublishMap_Response) -> bool;
    fn rtabmap_msgs__srv__PublishMap_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PublishMap_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__PublishMap_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PublishMap_Response>);
    fn rtabmap_msgs__srv__PublishMap_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PublishMap_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<PublishMap_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__PublishMap_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PublishMap_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for PublishMap_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__PublishMap_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__PublishMap_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PublishMap_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__PublishMap_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__PublishMap_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__PublishMap_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PublishMap_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PublishMap_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/PublishMap_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__PublishMap_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__ResetPose_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__ResetPose_Request__init(msg: *mut ResetPose_Request) -> bool;
    fn rtabmap_msgs__srv__ResetPose_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ResetPose_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__ResetPose_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ResetPose_Request>);
    fn rtabmap_msgs__srv__ResetPose_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ResetPose_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<ResetPose_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__ResetPose_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__ResetPose_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__ResetPose_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ResetPose_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__ResetPose_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__ResetPose_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__ResetPose_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ResetPose_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ResetPose_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/ResetPose_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__ResetPose_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__ResetPose_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__ResetPose_Response__init(msg: *mut ResetPose_Response) -> bool;
    fn rtabmap_msgs__srv__ResetPose_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ResetPose_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__ResetPose_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ResetPose_Response>);
    fn rtabmap_msgs__srv__ResetPose_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ResetPose_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<ResetPose_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__ResetPose_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ResetPose_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for ResetPose_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__ResetPose_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__ResetPose_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ResetPose_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__ResetPose_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__ResetPose_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__ResetPose_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ResetPose_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ResetPose_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/ResetPose_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__ResetPose_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__SetGoal_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__SetGoal_Request__init(msg: *mut SetGoal_Request) -> bool;
    fn rtabmap_msgs__srv__SetGoal_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetGoal_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__SetGoal_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetGoal_Request>);
    fn rtabmap_msgs__srv__SetGoal_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetGoal_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetGoal_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__SetGoal_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetGoal_Request {
    /// Set either node_id or node_label
    pub node_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub node_label: rosidl_runtime_rs::String,

    /// optional: if not set, the base frame of the robot is used
    pub frame_id: rosidl_runtime_rs::String,

}



impl Default for SetGoal_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__SetGoal_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__SetGoal_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetGoal_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__SetGoal_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__SetGoal_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__SetGoal_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetGoal_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetGoal_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/SetGoal_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__SetGoal_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__SetGoal_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__SetGoal_Response__init(msg: *mut SetGoal_Response) -> bool;
    fn rtabmap_msgs__srv__SetGoal_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetGoal_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__SetGoal_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetGoal_Response>);
    fn rtabmap_msgs__srv__SetGoal_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetGoal_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetGoal_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__SetGoal_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetGoal_Response {
    /// response
    pub path_ids: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub path_poses: rosidl_runtime_rs::Sequence<geometry_msgs::msg::rmw::Pose>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub planning_time: f32,

}



impl Default for SetGoal_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__SetGoal_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__SetGoal_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetGoal_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__SetGoal_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__SetGoal_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__SetGoal_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetGoal_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetGoal_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/SetGoal_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__SetGoal_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__SetLabel_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__SetLabel_Request__init(msg: *mut SetLabel_Request) -> bool;
    fn rtabmap_msgs__srv__SetLabel_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetLabel_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__SetLabel_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetLabel_Request>);
    fn rtabmap_msgs__srv__SetLabel_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetLabel_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetLabel_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__SetLabel_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetLabel_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub node_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub node_label: rosidl_runtime_rs::String,

}



impl Default for SetLabel_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__SetLabel_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__SetLabel_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetLabel_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__SetLabel_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__SetLabel_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__SetLabel_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetLabel_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetLabel_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/SetLabel_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__SetLabel_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__SetLabel_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__SetLabel_Response__init(msg: *mut SetLabel_Response) -> bool;
    fn rtabmap_msgs__srv__SetLabel_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetLabel_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__SetLabel_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetLabel_Response>);
    fn rtabmap_msgs__srv__SetLabel_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetLabel_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetLabel_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__SetLabel_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetLabel_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for SetLabel_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__SetLabel_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__SetLabel_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetLabel_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__SetLabel_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__SetLabel_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__SetLabel_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetLabel_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetLabel_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/SetLabel_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__SetLabel_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__RemoveLabel_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__RemoveLabel_Request__init(msg: *mut RemoveLabel_Request) -> bool;
    fn rtabmap_msgs__srv__RemoveLabel_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RemoveLabel_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__RemoveLabel_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RemoveLabel_Request>);
    fn rtabmap_msgs__srv__RemoveLabel_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RemoveLabel_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<RemoveLabel_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__RemoveLabel_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RemoveLabel_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub label: rosidl_runtime_rs::String,

}



impl Default for RemoveLabel_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__RemoveLabel_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__RemoveLabel_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RemoveLabel_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__RemoveLabel_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__RemoveLabel_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__RemoveLabel_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RemoveLabel_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RemoveLabel_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/RemoveLabel_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__RemoveLabel_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__RemoveLabel_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__RemoveLabel_Response__init(msg: *mut RemoveLabel_Response) -> bool;
    fn rtabmap_msgs__srv__RemoveLabel_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RemoveLabel_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__RemoveLabel_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RemoveLabel_Response>);
    fn rtabmap_msgs__srv__RemoveLabel_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RemoveLabel_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<RemoveLabel_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__RemoveLabel_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RemoveLabel_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for RemoveLabel_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__RemoveLabel_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__RemoveLabel_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RemoveLabel_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__RemoveLabel_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__RemoveLabel_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__RemoveLabel_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RemoveLabel_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RemoveLabel_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/RemoveLabel_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__RemoveLabel_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetPlan_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__GetPlan_Request__init(msg: *mut GetPlan_Request) -> bool;
    fn rtabmap_msgs__srv__GetPlan_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetPlan_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__GetPlan_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetPlan_Request>);
    fn rtabmap_msgs__srv__GetPlan_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetPlan_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetPlan_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__GetPlan_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetPlan_Request {
    /// The final node of the goal (set 0 to use pose instead)
    pub goal_node: i32,

    /// The final pose of the goal position (used only if goalNodeId=0)
    pub goal: geometry_msgs::msg::rmw::PoseStamped,

    /// How many meters from the map's graph we can plan (0=infinite)
    pub tolerance: f32,

}



impl Default for GetPlan_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__GetPlan_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__GetPlan_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetPlan_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetPlan_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetPlan_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetPlan_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetPlan_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetPlan_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/GetPlan_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetPlan_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetPlan_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__GetPlan_Response__init(msg: *mut GetPlan_Response) -> bool;
    fn rtabmap_msgs__srv__GetPlan_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetPlan_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__GetPlan_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetPlan_Response>);
    fn rtabmap_msgs__srv__GetPlan_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetPlan_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetPlan_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__GetPlan_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetPlan_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub plan: super::super::msg::rmw::Path,

}



impl Default for GetPlan_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__GetPlan_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__GetPlan_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetPlan_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetPlan_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetPlan_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetPlan_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetPlan_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetPlan_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/GetPlan_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetPlan_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__AddLink_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__AddLink_Request__init(msg: *mut AddLink_Request) -> bool;
    fn rtabmap_msgs__srv__AddLink_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AddLink_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__AddLink_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AddLink_Request>);
    fn rtabmap_msgs__srv__AddLink_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AddLink_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<AddLink_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__AddLink_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AddLink_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub link: super::super::msg::rmw::Link,

}



impl Default for AddLink_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__AddLink_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__AddLink_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AddLink_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__AddLink_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__AddLink_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__AddLink_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AddLink_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AddLink_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/AddLink_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__AddLink_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__AddLink_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__AddLink_Response__init(msg: *mut AddLink_Response) -> bool;
    fn rtabmap_msgs__srv__AddLink_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AddLink_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__AddLink_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AddLink_Response>);
    fn rtabmap_msgs__srv__AddLink_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AddLink_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<AddLink_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__AddLink_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AddLink_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for AddLink_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__AddLink_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__AddLink_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AddLink_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__AddLink_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__AddLink_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__AddLink_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AddLink_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AddLink_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/AddLink_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__AddLink_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetNodeData_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__GetNodeData_Request__init(msg: *mut GetNodeData_Request) -> bool;
    fn rtabmap_msgs__srv__GetNodeData_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetNodeData_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__GetNodeData_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetNodeData_Request>);
    fn rtabmap_msgs__srv__GetNodeData_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetNodeData_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetNodeData_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__GetNodeData_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetNodeData_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub ids: rosidl_runtime_rs::Sequence<i32>,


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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__GetNodeData_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__GetNodeData_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetNodeData_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetNodeData_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetNodeData_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetNodeData_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetNodeData_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetNodeData_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/GetNodeData_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetNodeData_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetNodeData_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__GetNodeData_Response__init(msg: *mut GetNodeData_Response) -> bool;
    fn rtabmap_msgs__srv__GetNodeData_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetNodeData_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__GetNodeData_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetNodeData_Response>);
    fn rtabmap_msgs__srv__GetNodeData_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetNodeData_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetNodeData_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__GetNodeData_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetNodeData_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub data: rosidl_runtime_rs::Sequence<super::super::msg::rmw::Node>,

}



impl Default for GetNodeData_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__GetNodeData_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__GetNodeData_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetNodeData_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetNodeData_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetNodeData_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetNodeData_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetNodeData_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetNodeData_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/GetNodeData_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetNodeData_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetNodesInRadius_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__GetNodesInRadius_Request__init(msg: *mut GetNodesInRadius_Request) -> bool;
    fn rtabmap_msgs__srv__GetNodesInRadius_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetNodesInRadius_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__GetNodesInRadius_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetNodesInRadius_Request>);
    fn rtabmap_msgs__srv__GetNodesInRadius_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetNodesInRadius_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetNodesInRadius_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__GetNodesInRadius_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__GetNodesInRadius_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__GetNodesInRadius_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetNodesInRadius_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetNodesInRadius_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetNodesInRadius_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetNodesInRadius_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetNodesInRadius_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetNodesInRadius_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/GetNodesInRadius_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetNodesInRadius_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetNodesInRadius_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__GetNodesInRadius_Response__init(msg: *mut GetNodesInRadius_Response) -> bool;
    fn rtabmap_msgs__srv__GetNodesInRadius_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetNodesInRadius_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__GetNodesInRadius_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetNodesInRadius_Response>);
    fn rtabmap_msgs__srv__GetNodesInRadius_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetNodesInRadius_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetNodesInRadius_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__GetNodesInRadius_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetNodesInRadius_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub ids: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub poses: rosidl_runtime_rs::Sequence<geometry_msgs::msg::rmw::Pose>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub dists_sqr: rosidl_runtime_rs::Sequence<f32>,

}



impl Default for GetNodesInRadius_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__GetNodesInRadius_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__GetNodesInRadius_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetNodesInRadius_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetNodesInRadius_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetNodesInRadius_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GetNodesInRadius_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetNodesInRadius_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetNodesInRadius_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/GetNodesInRadius_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GetNodesInRadius_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__LoadDatabase_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__LoadDatabase_Request__init(msg: *mut LoadDatabase_Request) -> bool;
    fn rtabmap_msgs__srv__LoadDatabase_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<LoadDatabase_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__LoadDatabase_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<LoadDatabase_Request>);
    fn rtabmap_msgs__srv__LoadDatabase_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<LoadDatabase_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<LoadDatabase_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__LoadDatabase_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LoadDatabase_Request {
    /// Local database path on which rtabmap is running.
    /// If the path doesn't exist, a new database will be created.
    pub database_path: rosidl_runtime_rs::String,

    /// If the database already exists, data will be cleared if true.
    pub clear: bool,

}



impl Default for LoadDatabase_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__LoadDatabase_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__LoadDatabase_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for LoadDatabase_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__LoadDatabase_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__LoadDatabase_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__LoadDatabase_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for LoadDatabase_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for LoadDatabase_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/LoadDatabase_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__LoadDatabase_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__LoadDatabase_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__LoadDatabase_Response__init(msg: *mut LoadDatabase_Response) -> bool;
    fn rtabmap_msgs__srv__LoadDatabase_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<LoadDatabase_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__LoadDatabase_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<LoadDatabase_Response>);
    fn rtabmap_msgs__srv__LoadDatabase_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<LoadDatabase_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<LoadDatabase_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__LoadDatabase_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LoadDatabase_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for LoadDatabase_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__LoadDatabase_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__LoadDatabase_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for LoadDatabase_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__LoadDatabase_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__LoadDatabase_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__LoadDatabase_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for LoadDatabase_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for LoadDatabase_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/LoadDatabase_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__LoadDatabase_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__DetectMoreLoopClosures_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__DetectMoreLoopClosures_Request__init(msg: *mut DetectMoreLoopClosures_Request) -> bool;
    fn rtabmap_msgs__srv__DetectMoreLoopClosures_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DetectMoreLoopClosures_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__DetectMoreLoopClosures_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DetectMoreLoopClosures_Request>);
    fn rtabmap_msgs__srv__DetectMoreLoopClosures_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DetectMoreLoopClosures_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<DetectMoreLoopClosures_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__DetectMoreLoopClosures_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__DetectMoreLoopClosures_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__DetectMoreLoopClosures_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DetectMoreLoopClosures_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__DetectMoreLoopClosures_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__DetectMoreLoopClosures_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__DetectMoreLoopClosures_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DetectMoreLoopClosures_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DetectMoreLoopClosures_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/DetectMoreLoopClosures_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__DetectMoreLoopClosures_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__DetectMoreLoopClosures_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__DetectMoreLoopClosures_Response__init(msg: *mut DetectMoreLoopClosures_Response) -> bool;
    fn rtabmap_msgs__srv__DetectMoreLoopClosures_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DetectMoreLoopClosures_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__DetectMoreLoopClosures_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DetectMoreLoopClosures_Response>);
    fn rtabmap_msgs__srv__DetectMoreLoopClosures_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DetectMoreLoopClosures_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<DetectMoreLoopClosures_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__DetectMoreLoopClosures_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DetectMoreLoopClosures_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub detected: i32,

}



impl Default for DetectMoreLoopClosures_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__DetectMoreLoopClosures_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__DetectMoreLoopClosures_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DetectMoreLoopClosures_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__DetectMoreLoopClosures_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__DetectMoreLoopClosures_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__DetectMoreLoopClosures_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DetectMoreLoopClosures_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DetectMoreLoopClosures_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/DetectMoreLoopClosures_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__DetectMoreLoopClosures_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GlobalBundleAdjustment_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__GlobalBundleAdjustment_Request__init(msg: *mut GlobalBundleAdjustment_Request) -> bool;
    fn rtabmap_msgs__srv__GlobalBundleAdjustment_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GlobalBundleAdjustment_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__GlobalBundleAdjustment_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GlobalBundleAdjustment_Request>);
    fn rtabmap_msgs__srv__GlobalBundleAdjustment_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GlobalBundleAdjustment_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GlobalBundleAdjustment_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__GlobalBundleAdjustment_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__GlobalBundleAdjustment_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__GlobalBundleAdjustment_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GlobalBundleAdjustment_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GlobalBundleAdjustment_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GlobalBundleAdjustment_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GlobalBundleAdjustment_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GlobalBundleAdjustment_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GlobalBundleAdjustment_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/GlobalBundleAdjustment_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GlobalBundleAdjustment_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GlobalBundleAdjustment_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__GlobalBundleAdjustment_Response__init(msg: *mut GlobalBundleAdjustment_Response) -> bool;
    fn rtabmap_msgs__srv__GlobalBundleAdjustment_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GlobalBundleAdjustment_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__GlobalBundleAdjustment_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GlobalBundleAdjustment_Response>);
    fn rtabmap_msgs__srv__GlobalBundleAdjustment_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GlobalBundleAdjustment_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GlobalBundleAdjustment_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__GlobalBundleAdjustment_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GlobalBundleAdjustment_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GlobalBundleAdjustment_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__GlobalBundleAdjustment_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__GlobalBundleAdjustment_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GlobalBundleAdjustment_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GlobalBundleAdjustment_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GlobalBundleAdjustment_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__GlobalBundleAdjustment_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GlobalBundleAdjustment_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GlobalBundleAdjustment_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/GlobalBundleAdjustment_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__GlobalBundleAdjustment_Response() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__CleanupLocalGrids_Request() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__CleanupLocalGrids_Request__init(msg: *mut CleanupLocalGrids_Request) -> bool;
    fn rtabmap_msgs__srv__CleanupLocalGrids_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CleanupLocalGrids_Request>, size: usize) -> bool;
    fn rtabmap_msgs__srv__CleanupLocalGrids_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CleanupLocalGrids_Request>);
    fn rtabmap_msgs__srv__CleanupLocalGrids_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CleanupLocalGrids_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<CleanupLocalGrids_Request>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__CleanupLocalGrids_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__CleanupLocalGrids_Request__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__CleanupLocalGrids_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CleanupLocalGrids_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__CleanupLocalGrids_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__CleanupLocalGrids_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__CleanupLocalGrids_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CleanupLocalGrids_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CleanupLocalGrids_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/CleanupLocalGrids_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__CleanupLocalGrids_Request() }
  }
}


#[link(name = "rtabmap_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__CleanupLocalGrids_Response() -> *const std::ffi::c_void;
}

#[link(name = "rtabmap_msgs__rosidl_generator_c")]
extern "C" {
    fn rtabmap_msgs__srv__CleanupLocalGrids_Response__init(msg: *mut CleanupLocalGrids_Response) -> bool;
    fn rtabmap_msgs__srv__CleanupLocalGrids_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CleanupLocalGrids_Response>, size: usize) -> bool;
    fn rtabmap_msgs__srv__CleanupLocalGrids_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CleanupLocalGrids_Response>);
    fn rtabmap_msgs__srv__CleanupLocalGrids_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CleanupLocalGrids_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<CleanupLocalGrids_Response>) -> bool;
}

// Corresponds to rtabmap_msgs__srv__CleanupLocalGrids_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CleanupLocalGrids_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub modified: i32,

}



impl Default for CleanupLocalGrids_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rtabmap_msgs__srv__CleanupLocalGrids_Response__init(&mut msg as *mut _) {
        panic!("Call to rtabmap_msgs__srv__CleanupLocalGrids_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CleanupLocalGrids_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__CleanupLocalGrids_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__CleanupLocalGrids_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rtabmap_msgs__srv__CleanupLocalGrids_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CleanupLocalGrids_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CleanupLocalGrids_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rtabmap_msgs/srv/CleanupLocalGrids_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rtabmap_msgs__srv__CleanupLocalGrids_Response() }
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


