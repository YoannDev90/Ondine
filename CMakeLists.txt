cmake_minimum_required(VERSION 3.21)

project(ondine VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(Qt6 6.4 REQUIRED COMPONENTS Core Qml Quick Network)
qt_standard_project_setup(REQUIRES 6.4)

add_subdirectory(src/plugin)
add_subdirectory(tools/qmlrun)

include(GNUInstallDirs)
install(DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR}/plasma/org.ondine.wallpaper
        DESTINATION ${CMAKE_INSTALL_DATADIR}/plasma/wallpapers)
install(DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR}/plasma/kwin/ondine-focus
        DESTINATION ${CMAKE_INSTALL_DATADIR}/kwin/scripts)
install(FILES ${CMAKE_CURRENT_SOURCE_DIR}/packaging/ondined.service
        DESTINATION ${CMAKE_INSTALL_LIBDIR}/systemd/user
)

include(CTest)
if(BUILD_TESTING)
    add_test(
        NAME bridge_streams_frames
        COMMAND ${CMAKE_CURRENT_SOURCE_DIR}/tests/plugin/run.sh
                ${CMAKE_CURRENT_BINARY_DIR}/src/plugin
                ${CMAKE_CURRENT_SOURCE_DIR}/tests/plugin/bridge_test.qml
    )
    add_test(
        NAME defaults_paths
        COMMAND ${CMAKE_BINARY_DIR}/bin/qmlrun
                --platform offscreen
                -I ${CMAKE_CURRENT_BINARY_DIR}/src/plugin
                ${CMAKE_CURRENT_SOURCE_DIR}/tests/plugin/defaults_test.qml
    )
endif()
