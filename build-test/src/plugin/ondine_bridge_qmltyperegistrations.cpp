/****************************************************************************
** Generated QML type registration code
**
** WARNING! All changes made in this file will be lost!
*****************************************************************************/

#include <QtQml/qqml.h>
#include <QtQml/qqmlmoduleregistration.h>

#if __has_include(<bridge.h>)
#  include <bridge.h>
#endif
#if __has_include(<defaults.h>)
#  include <defaults.h>
#endif
#if __has_include(<scene_index.h>)
#  include <scene_index.h>
#endif


#if !defined(QT_STATIC)
#define Q_QMLTYPE_EXPORT Q_DECL_EXPORT
#else
#define Q_QMLTYPE_EXPORT
#endif
Q_QMLTYPE_EXPORT void qml_register_types_org_ondine_bridge()
{
    QT_WARNING_PUSH QT_WARNING_DISABLE_DEPRECATED
    qmlRegisterTypesAndRevisions<OndineBridge>("org.ondine.bridge", 1);
    qmlRegisterTypesAndRevisions<OndineDefaults>("org.ondine.bridge", 1);
    qmlRegisterTypesAndRevisions<OndineSceneIndex>("org.ondine.bridge", 1);
    QT_WARNING_POP
    qmlRegisterModule("org.ondine.bridge", 1, 0);
}

static const QQmlModuleRegistration orgondinebridgeRegistration("org.ondine.bridge", qml_register_types_org_ondine_bridge);
