# generated from rosidl_cmake/cmake/rosidl_cmake_aggregate_target-extras.cmake.in

# Create a convenience aggregate target rtabmap_msgs::rtabmap_msgs
# that links all generated interface targets, so downstream packages can use
# a single modern CMake target name instead of ${rtabmap_msgs_TARGETS}.
if(rtabmap_msgs_TARGETS AND NOT TARGET rtabmap_msgs::rtabmap_msgs)
  add_library(rtabmap_msgs::rtabmap_msgs INTERFACE IMPORTED)
  set_target_properties(rtabmap_msgs::rtabmap_msgs PROPERTIES
    INTERFACE_LINK_LIBRARIES "${rtabmap_msgs_TARGETS}")
endif()
