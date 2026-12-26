/****************************************************************************
** Meta object code from reading C++ file 'bridge.h'
**
** Created by: The Qt Meta Object Compiler version 68 (Qt 6.8.2)
**
** WARNING! All changes made in this file will be lost!
*****************************************************************************/

#include "../../../../../src/plugin/bridge.h"
#include <QtCore/qmetatype.h>

#include <QtCore/qtmochelpers.h>

#include <memory>


#include <QtCore/qxptype_traits.h>
#if !defined(Q_MOC_OUTPUT_REVISION)
#error "The header file 'bridge.h' doesn't include <QObject>."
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
struct qt_meta_tag_ZN12OndineBridgeE_t {};
} // unnamed namespace


#ifdef QT_MOC_HAS_STRINGDATA
static constexpr auto qt_meta_stringdata_ZN12OndineBridgeE = QtMocHelpers::stringData(
    "OndineBridge",
    "QML.Element",
    "auto",
    "socketPathChanged",
    "",
    "connectedChanged",
    "statusChanged",
    "channelsChanged",
    "socketPath",
    "connected",
    "status",
    "frameTime",
    "energy",
    "reach",
    "phase",
    "spread",
    "tint",
    "glow"
);
#else  // !QT_MOC_HAS_STRINGDATA
#error "qtmochelpers.h not found or too old."
#endif // !QT_MOC_HAS_STRINGDATA

Q_CONSTINIT static const uint qt_meta_data_ZN12OndineBridgeE[] = {

 // content:
      12,       // revision
       0,       // classname
       1,   14, // classinfo
       4,   16, // methods
      10,   44, // properties
       0,    0, // enums/sets
       0,    0, // constructors
       0,       // flags
       4,       // signalCount

 // classinfo: key, value
       1,    2,

 // signals: name, argc, parameters, tag, flags, initial metatype offsets
       3,    0,   40,    4, 0x06,   11 /* Public */,
       5,    0,   41,    4, 0x06,   12 /* Public */,
       6,    0,   42,    4, 0x06,   13 /* Public */,
       7,    0,   43,    4, 0x06,   14 /* Public */,

 // signals: parameters
    QMetaType::Void,
    QMetaType::Void,
    QMetaType::Void,
    QMetaType::Void,

 // properties: name, type, flags, notifyId, revision
       8, QMetaType::QString, 0x00015103, uint(0), 0,
       9, QMetaType::Bool, 0x00015001, uint(1), 0,
      10, QMetaType::QString, 0x00015001, uint(2), 0,
      11, QMetaType::Double, 0x00015001, uint(3), 0,
      12, QMetaType::Double, 0x00015001, uint(3), 0,
      13, QMetaType::Double, 0x00015001, uint(3), 0,
      14, QMetaType::Double, 0x00015001, uint(3), 0,
      15, QMetaType::Double, 0x00015001, uint(3), 0,
      16, QMetaType::Double, 0x00015001, uint(3), 0,
      17, QMetaType::Double, 0x00015001, uint(3), 0,

       0        // eod
};

Q_CONSTINIT const QMetaObject OndineBridge::staticMetaObject = { {
    QMetaObject::SuperData::link<QObject::staticMetaObject>(),
    qt_meta_stringdata_ZN12OndineBridgeE.offsetsAndSizes,
    qt_meta_data_ZN12OndineBridgeE,
    qt_static_metacall,
    nullptr,
    qt_metaTypeArray<
        // property 'socketPath'
        QString,
        // property 'connected'
        bool,
        // property 'status'
        QString,
        // property 'frameTime'
        double,
        // property 'energy'
        double,
        // property 'reach'
        double,
        // property 'phase'
        double,
        // property 'spread'
        double,
        // property 'tint'
        double,
        // property 'glow'
        double,
        // Q_OBJECT / Q_GADGET
        OndineBridge,
        // method 'socketPathChanged'
        void,
        // method 'connectedChanged'
        void,
        // method 'statusChanged'
        void,
        // method 'channelsChanged'
        void
    >,
    nullptr
} };

void OndineBridge::qt_static_metacall(QObject *_o, QMetaObject::Call _c, int _id, void **_a)
{
    auto *_t = static_cast<OndineBridge *>(_o);
    if (_c == QMetaObject::InvokeMetaMethod) {
        switch (_id) {
        case 0: _t->socketPathChanged(); break;
        case 1: _t->connectedChanged(); break;
        case 2: _t->statusChanged(); break;
        case 3: _t->channelsChanged(); break;
        default: ;
        }
    }
    if (_c == QMetaObject::IndexOfMethod) {
        int *result = reinterpret_cast<int *>(_a[0]);
        {
            using _q_method_type = void (OndineBridge::*)();
            if (_q_method_type _q_method = &OndineBridge::socketPathChanged; *reinterpret_cast<_q_method_type *>(_a[1]) == _q_method) {
                *result = 0;
                return;
            }
        }
        {
            using _q_method_type = void (OndineBridge::*)();
            if (_q_method_type _q_method = &OndineBridge::connectedChanged; *reinterpret_cast<_q_method_type *>(_a[1]) == _q_method) {
                *result = 1;
                return;
            }
        }
        {
            using _q_method_type = void (OndineBridge::*)();
            if (_q_method_type _q_method = &OndineBridge::statusChanged; *reinterpret_cast<_q_method_type *>(_a[1]) == _q_method) {
                *result = 2;
                return;
            }
        }
        {
            using _q_method_type = void (OndineBridge::*)();
            if (_q_method_type _q_method = &OndineBridge::channelsChanged; *reinterpret_cast<_q_method_type *>(_a[1]) == _q_method) {
                *result = 3;
                return;
            }
        }
    }
    if (_c == QMetaObject::ReadProperty) {
        void *_v = _a[0];
        switch (_id) {
        case 0: *reinterpret_cast< QString*>(_v) = _t->socketPath(); break;
        case 1: *reinterpret_cast< bool*>(_v) = _t->connected(); break;
        case 2: *reinterpret_cast< QString*>(_v) = _t->status(); break;
        case 3: *reinterpret_cast< double*>(_v) = _t->frameTime(); break;
        case 4: *reinterpret_cast< double*>(_v) = _t->energy(); break;
        case 5: *reinterpret_cast< double*>(_v) = _t->reach(); break;
        case 6: *reinterpret_cast< double*>(_v) = _t->phase(); break;
        case 7: *reinterpret_cast< double*>(_v) = _t->spread(); break;
        case 8: *reinterpret_cast< double*>(_v) = _t->tint(); break;
        case 9: *reinterpret_cast< double*>(_v) = _t->glow(); break;
        default: break;
        }
    }
    if (_c == QMetaObject::WriteProperty) {
        void *_v = _a[0];
        switch (_id) {
        case 0: _t->setSocketPath(*reinterpret_cast< QString*>(_v)); break;
        default: break;
        }
    }
}

const QMetaObject *OndineBridge::metaObject() const
{
    return QObject::d_ptr->metaObject ? QObject::d_ptr->dynamicMetaObject() : &staticMetaObject;
}

void *OndineBridge::qt_metacast(const char *_clname)
{
    if (!_clname) return nullptr;
    if (!strcmp(_clname, qt_meta_stringdata_ZN12OndineBridgeE.stringdata0))
        return static_cast<void*>(this);
    return QObject::qt_metacast(_clname);
}

int OndineBridge::qt_metacall(QMetaObject::Call _c, int _id, void **_a)
{
    _id = QObject::qt_metacall(_c, _id, _a);
    if (_id < 0)
        return _id;
    if (_c == QMetaObject::InvokeMetaMethod) {
        if (_id < 4)
            qt_static_metacall(this, _c, _id, _a);
        _id -= 4;
    }
    if (_c == QMetaObject::RegisterMethodArgumentMetaType) {
        if (_id < 4)
            *reinterpret_cast<QMetaType *>(_a[0]) = QMetaType();
        _id -= 4;
    }
    if (_c == QMetaObject::ReadProperty || _c == QMetaObject::WriteProperty
            || _c == QMetaObject::ResetProperty || _c == QMetaObject::BindableProperty
            || _c == QMetaObject::RegisterPropertyMetaType) {
        qt_static_metacall(this, _c, _id, _a);
        _id -= 10;
    }
    return _id;
}

// SIGNAL 0
void OndineBridge::socketPathChanged()
{
    QMetaObject::activate(this, &staticMetaObject, 0, nullptr);
}

// SIGNAL 1
void OndineBridge::connectedChanged()
{
    QMetaObject::activate(this, &staticMetaObject, 1, nullptr);
}

// SIGNAL 2
void OndineBridge::statusChanged()
{
    QMetaObject::activate(this, &staticMetaObject, 2, nullptr);
}

// SIGNAL 3
void OndineBridge::channelsChanged()
{
    QMetaObject::activate(this, &staticMetaObject, 3, nullptr);
}
QT_WARNING_POP
