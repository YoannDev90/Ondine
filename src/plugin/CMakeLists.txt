add_library(ondine_bridge SHARED
    bridge.cpp
    bridge.h
    defaults.cpp
    defaults.h
    scene_index.cpp
    scene_index.h
    scene_library.cpp
    scene_library.h
)

target_link_libraries(ondine_bridge PUBLIC
    Qt6::Core
    Qt6::Gui
    Qt6::Quick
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
        scene_library.h
        scene_library.cpp
    QML_FILES
        Host.qml
)

include(GNUInstallDirs)
install(TARGETS ondine_bridge LIBRARY DESTINATION ${CMAKE_INSTALL_LIBDIR})
# Install the plugin as a target, not as a copied file: CMake then rewrites its
# rpath for the install prefix instead of shipping the build tree's path. The
# generated dir map qrc is editor tooling and records absolute build paths, so
# it is left out.
set(ONDINE_QML_DIR ${CMAKE_INSTALL_LIBDIR}/qt6/qml/org/ondine/bridge)
install(TARGETS ondine_bridgeplugin LIBRARY DESTINATION ${ONDINE_QML_DIR})
install(FILES
        ${CMAKE_CURRENT_BINARY_DIR}/org/ondine/bridge/qmldir
        ${CMAKE_CURRENT_BINARY_DIR}/org/ondine/bridge/Host.qml
        ${CMAKE_CURRENT_BINARY_DIR}/org/ondine/bridge/ondine_bridge.qmltypes
        DESTINATION ${CMAKE_INSTALL_LIBDIR}/qt6/qml/org/ondine/bridge)
set_target_properties(ondine_bridge PROPERTIES BUILD_WITH_INSTALL_RPATH ON)
# The plugin must find libondine_bridge.so next to the prefix's lib dir, and
# the path has to be relative: an absolute one would bake the build tree in.
file(RELATIVE_PATH ONDINE_LIB_REL "/${ONDINE_QML_DIR}" "/${CMAKE_INSTALL_LIBDIR}")
set_target_properties(ondine_bridgeplugin PROPERTIES
    BUILD_WITH_INSTALL_RPATH OFF
    INSTALL_RPATH "\$ORIGIN/${ONDINE_LIB_REL}"
)
