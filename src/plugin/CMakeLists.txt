add_library(ondine_bridge SHARED
    bridge.cpp
    bridge.h
    defaults.cpp
    defaults.h
    scene_index.cpp
    scene_index.h
)

target_link_libraries(ondine_bridge PUBLIC
    Qt6::Core
    Qt6::Qml
    Qt6::Network
)

qt_add_qml_module(ondine_bridge
    URI org.ondine.bridge
    VERSION 1.0
    OUTPUT_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}/org/ondine/bridge
    SOURCES
        bridge.h
        bridge.cpp
        defaults.h
        defaults.cpp
        scene_index.h
        scene_index.cpp
    QML_FILES
        Host.qml
)

include(GNUInstallDirs)
install(TARGETS ondine_bridge LIBRARY DESTINATION ${CMAKE_INSTALL_LIBDIR})
# Install the plugin as a target, not as a copied file: CMake then rewrites its
# rpath for the install prefix instead of shipping the build tree's path. The
# generated dir map qrc is editor tooling and records absolute build paths, so
# it is left out.
install(TARGETS ondine_bridgeplugin
        LIBRARY DESTINATION ${CMAKE_INSTALL_LIBDIR}/qt6/qml/org/ondine/bridge)
install(FILES
        ${CMAKE_CURRENT_BINARY_DIR}/org/ondine/bridge/qmldir
        ${CMAKE_CURRENT_BINARY_DIR}/org/ondine/bridge/Host.qml
        ${CMAKE_CURRENT_BINARY_DIR}/org/ondine/bridge/ondine_bridge.qmltypes
        DESTINATION ${CMAKE_INSTALL_LIBDIR}/qt6/qml/org/ondine/bridge)
set_target_properties(ondine_bridge PROPERTIES BUILD_WITH_INSTALL_RPATH ON)
# The plugin lands in the QML import path and links the library from /usr/lib,
# which the loader already searches: a build rpath would only leak $srcdir.
set_target_properties(ondine_bridgeplugin PROPERTIES
    BUILD_WITH_INSTALL_RPATH OFF
    INSTALL_RPATH ""
)
