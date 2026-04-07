# Copyright (c) Meta Platforms, Inc. and affiliates.
#
# This source code is licensed under the MIT license found in the
# LICENSE file in the root directory of this source tree.

include(FetchContent)
FetchContent_Declare(
  googletest
  URL https://github.com/google/googletest/archive/refs/tags/v1.14.0.zip
)
# For Windows: Prevent overriding the parent project's compiler/linker settings
set(gtest_force_shared_crt ON CACHE BOOL "" FORCE)
FetchContent_MakeAvailable(googletest)

include(GoogleTest)

file(GLOB test "*.cpp")

foreach(testfile ${test})
  # ${testfile} is in the format of SomeTest.cpp
  string(REPLACE ".cpp" "_test" no_ext_name ${testfile})
  # ${no_ext_name} is in the format of SomeTest_test
  get_filename_component(test_bin ${no_ext_name} NAME)
  # ${test_bin} is in the format of SomeTest_test
  add_executable(${test_bin} ${testfile})
  target_include_directories(${test_bin} BEFORE PRIVATE "${googletest_SOURCE_DIR}/googletest/include" "${googletest_SOURCE_DIR}/googlemock/include")
  target_link_libraries(${test_bin} PRIVATE sparta::sparta GTest::gmock_main)
  gtest_discover_tests(${test_bin})
endforeach()
