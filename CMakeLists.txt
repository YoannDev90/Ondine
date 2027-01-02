cmake_minimum_required(VERSION 3.21)

project(ondine VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

# Packaging tools reject build paths baked into binaries, and nothing needs a
# build rpath once installed: /usr/lib is already in the loader path.
set(CMAKE_BUILD_WITH_INSTALL_RPATH OFF)
set(CMAKE_INSTALL_RPATH "")
set(CMAKE_INSTALL_RPATH_USE_LINK_PATH OFF)
# The qmlls ini and its dir map record absolute build paths; they are editor
# conveniences, not runtime needs.
set(QT_QML_GENERATE_QMLLS_INI OFF)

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
install(DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR}/scenes/
        DESTINATION ${CMAKE_INSTALL_DATADIR}/ondine/scenes
        FILES_MATCHING PATTERN "*.ond")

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
    add_test(
        NAME scene_library_lists_built_scenes
        COMMAND ${CMAKE_CURRENT_SOURCE_DIR}/tests/plugin/run_library.sh
                ${CMAKE_CURRENT_BINARY_DIR}/src/plugin
                ${CMAKE_CURRENT_SOURCE_DIR}/tests/plugin/scene_library_test.qml
    )
    # The page is checked against fake scenes, so the gallery has something to
    # show and the test does not depend on what the user installed.
    add_test(
        NAME config_page_matches_the_kcm
        COMMAND ${CMAKE_CURRENT_SOURCE_DIR}/tests/plugin/run_config_test.sh
                ${CMAKE_CURRENT_BINARY_DIR}/src/plugin
    )
    # 77 means Kirigami is not installed: the page cannot load, nothing to check.
    set_tests_properties(config_page_matches_the_kcm PROPERTIES SKIP_RETURN_CODE 77)
endif()
