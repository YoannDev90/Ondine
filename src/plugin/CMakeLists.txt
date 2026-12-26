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
install(DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}/org
        DESTINATION ${CMAKE_INSTALL_LIBDIR}/qt6/qml
)
set_target_properties(ondine_bridge PROPERTIES BUILD_WITH_INSTALL_RPATH ON)
