# CMake generated Testfile for 
# Source directory: /home/hyukseong/code_devel01/rtabmap_ros/rtabmap_conversions
# Build directory: /home/hyukseong/code_devel01/rtabmap_ros/build/rtabmap_conversions
# 
# This file includes the relevant testing commands required for 
# testing this directory and lists subdirectories to be tested as well.
add_test(test_msg_conversion "/usr/bin/python3" "-u" "/opt/ros/humble/share/ament_cmake_test/cmake/run_test.py" "/home/hyukseong/code_devel01/rtabmap_ros/build/rtabmap_conversions/test_results/rtabmap_conversions/test_msg_conversion.gtest.xml" "--package-name" "rtabmap_conversions" "--output-file" "/home/hyukseong/code_devel01/rtabmap_ros/build/rtabmap_conversions/ament_cmake_gtest/test_msg_conversion.txt" "--command" "/home/hyukseong/code_devel01/rtabmap_ros/build/rtabmap_conversions/test_msg_conversion" "--gtest_output=xml:/home/hyukseong/code_devel01/rtabmap_ros/build/rtabmap_conversions/test_results/rtabmap_conversions/test_msg_conversion.gtest.xml")
set_tests_properties(test_msg_conversion PROPERTIES  LABELS "gtest" REQUIRED_FILES "/home/hyukseong/code_devel01/rtabmap_ros/build/rtabmap_conversions/test_msg_conversion" TIMEOUT "60" WORKING_DIRECTORY "/home/hyukseong/code_devel01/rtabmap_ros/build/rtabmap_conversions" _BACKTRACE_TRIPLES "/opt/ros/humble/share/ament_cmake_test/cmake/ament_add_test.cmake;125;add_test;/opt/ros/humble/share/ament_cmake_gtest/cmake/ament_add_gtest_test.cmake;86;ament_add_test;/opt/ros/humble/share/ament_cmake_gtest/cmake/ament_add_gtest.cmake;93;ament_add_gtest_test;/home/hyukseong/code_devel01/rtabmap_ros/rtabmap_conversions/CMakeLists.txt;136;ament_add_gtest;/home/hyukseong/code_devel01/rtabmap_ros/rtabmap_conversions/CMakeLists.txt;0;")
subdirs("gtest")
