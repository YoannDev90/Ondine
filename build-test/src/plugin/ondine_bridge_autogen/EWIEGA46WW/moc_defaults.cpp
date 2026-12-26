/****************************************************************************
** Meta object code from reading C++ file 'defaults.h'
**
** Created by: The Qt Meta Object Compiler version 68 (Qt 6.8.2)
**
** WARNING! All changes made in this file will be lost!
*****************************************************************************/

#include "../../../../../src/plugin/defaults.h"
#include <QtCore/qmetatype.h>

#include <QtCore/qtmochelpers.h>

#include <memory>


#include <QtCore/qxptype_traits.h>
#if !defined(Q_MOC_OUTPUT_REVISION)
#error "The header file 'defaults.h' doesn't include <QObject>."
#elif Q_MOC_OUTPUT_REVISION != 68
#error "This file was generated using the moc from 6.8.2. It"
#error "cannot be used with the include files from this version of Qt."
#error "(The moc has changed too much.)"
#endif

#ifndef Q_CONSTINIT
#define Q_CONSTINIT
#endif

QT_WARNING_PUSH
QT_WARNING_DISABLE_DEPRECATED
QT_WARNING_DISABLE_GCC("-Wuseless-cast")
namespace {
struct qt_meta_tag_ZN14OndineDefaultsE_t {};
} // unnamed namespace


#ifdef QT_MOC_HAS_STRINGDATA
static constexpr auto qt_meta_stringdata_ZN14OndineDefaultsE = QtMocHelpers::stringData(
    "OndineDefaults",
    "QML.Element",
    "Defaults",
    "QML.Singleton",
    "true",
    "socketPath",
    "sceneDir",
    "endpoint"
);
#else  // !QT_MOC_HAS_STRINGDATA
#error "qtmochelpers.h not found or too old."
#endif // !QT_MOC_HAS_STRINGDATA

Q_CONSTINIT static const uint qt_meta_data_ZN14OndineDefaultsE[] = {

 // content:
      12,       // revision
       0,       // classname
       2,   14, // classinfo
       0,    0, // methods
       3,   18, // properties
       0,    0, // enums/sets
       0,    0, // constructors
       0,       // flags
       0,       // signalCount

 // classinfo: key, value
       1,    2,
       3,    4,

 // properties: name, type, flags, notifyId, revision
       5, QMetaType::QString, 0x00015401, uint(-1), 0,
       6, QMetaType::QUrl, 0x00015401, uint(-1), 0,
       7, QMetaType::QUrl, 0x00015401, uint(-1), 0,

       0        // eod
};

Q_CONSTINIT const QMetaObject OndineDefaults::staticMetaObject = { {
    QMetaObject::SuperData::link<QObject::staticMetaObject>(),
    qt_meta_stringdata_ZN14OndineDefaultsE.offsetsAndSizes,
    qt_meta_data_ZN14OndineDefaultsE,
    qt_static_metacall,
    nullptr,
    qt_metaTypeArray<
        // property 'socketPath'
        QString,
        // property 'sceneDir'
        QUrl,
        // property 'endpoint'
        QUrl,
        // Q_OBJECT / Q_GADGET
        OndineDefaults
    >,
    nullptr
} };

void OndineDefaults::qt_static_metacall(QObject *_o, QMetaObject::Call _c, int _id, void **_a)
{
    auto *_t = static_cast<OndineDefaults *>(_o);
    if (_c == QMetaObject::ReadProperty) {
        void *_v = _a[0];
        switch (_id) {
        case 0: *reinterpret_cast< QString*>(_v) = _t->socketPath(); break;
        case 1: *reinterpret_cast< QUrl*>(_v) = _t->sceneDir(); break;
        case 2: *reinterpret_cast< QUrl*>(_v) = _t->endpoint(); break;
        default: break;
        }
    }
}

const QMetaObject *OndineDefaults::metaObject() const
{
    return QObject::d_ptr->metaObject ? QObject::d_ptr->dynamicMetaObject() : &staticMetaObject;
}

void *OndineDefaults::qt_metacast(const char *_clname)
{
    if (!_clname) return nullptr;
    if (!strcmp(_clname, qt_meta_stringdata_ZN14OndineDefaultsE.stringdata0))
        return static_cast<void*>(this);
    return QObject::qt_metacast(_clname);
}

int OndineDefaults::qt_metacall(QMetaObject::Call _c, int _id, void **_a)
{
    _id = QObject::qt_metacall(_c, _id, _a);
    if (_id < 0)
        return _id;
    if (_c == QMetaObject::ReadProperty || _c == QMetaObject::WriteProperty
            || _c == QMetaObject::ResetProperty || _c == QMetaObject::BindableProperty
            || _c == QMetaObject::RegisterPropertyMetaType) {
        qt_static_metacall(this, _c, _id, _a);
        _id -= 3;
    }
    return _id;
}
QT_WARNING_POP
