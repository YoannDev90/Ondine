# CMake generated Testfile for 
# Source directory: /workspace/project
# Build directory: /workspace/project/build-test
# 
# This file includes the relevant testing commands required for 
# testing this directory and lists subdirectories to be tested as well.
add_test([=[bridge_streams_frames]=] "/workspace/project/tests/plugin/run.sh" "/workspace/project/build-test/src/plugin" "/workspace/project/tests/plugin/bridge_test.qml")
set_tests_properties([=[bridge_streams_frames]=] PROPERTIES  _BACKTRACE_TRIPLES "/workspace/project/CMakeLists.txt;23;add_test;/workspace/project/CMakeLists.txt;0;")
subdirs("src/plugin")
