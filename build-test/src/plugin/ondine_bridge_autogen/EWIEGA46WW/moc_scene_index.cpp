/****************************************************************************
** Meta object code from reading C++ file 'scene_index.h'
**
** Created by: The Qt Meta Object Compiler version 68 (Qt 6.8.2)
**
** WARNING! All changes made in this file will be lost!
*****************************************************************************/

#include "../../../../../src/plugin/scene_index.h"
#include <QtCore/qmetatype.h>

#include <QtCore/qtmochelpers.h>

#include <memory>


#include <QtCore/qxptype_traits.h>
#if !defined(Q_MOC_OUTPUT_REVISION)
#error "The header file 'scene_index.h' doesn't include <QObject>."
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
struct qt_meta_tag_ZN16OndineSceneIndexE_t {};
} // unnamed namespace


#ifdef QT_MOC_HAS_STRINGDATA
static constexpr auto qt_meta_stringdata_ZN16OndineSceneIndexE = QtMocHelpers::stringData(
    "OndineSceneIndex",
    "QML.Element",
    "SceneIndex",
    "sceneDirChanged",
    "",
    "manifestChanged",
    "sceneDir",
    "generation",
    "hash",
    "layers",
    "QVariantList",
    "layerUrl",
    "background",
    "error"
);
#else  // !QT_MOC_HAS_STRINGDATA
#error "qtmochelpers.h not found or too old."
#endif // !QT_MOC_HAS_STRINGDATA

Q_CONSTINIT static const uint qt_meta_data_ZN16OndineSceneIndexE[] = {

 // content:
      12,       // revision
       0,       // classname
       1,   14, // classinfo
       2,   16, // methods
       7,   30, // properties
       0,    0, // enums/sets
       0,    0, // constructors
       0,       // flags
       2,       // signalCount

 // classinfo: key, value
       1,    2,

 // signals: name, argc, parameters, tag, flags, initial metatype offsets
       3,    0,   28,    4, 0x06,    8 /* Public */,
       5,    0,   29,    4, 0x06,    9 /* Public */,

 // signals: parameters
    QMetaType::Void,
    QMetaType::Void,

 // properties: name, type, flags, notifyId, revision
       6, QMetaType::QUrl, 0x00015103, uint(0), 0,
       7, QMetaType::Int, 0x00015001, uint(1), 0,
       8, QMetaType::QString, 0x00015001, uint(1), 0,
       9, 0x80000000 | 10, 0x00015009, uint(1), 0,
      11, QMetaType::QUrl, 0x00015001, uint(1), 0,
      12, QMetaType::QString, 0x00015001, uint(1), 0,
      13, QMetaType::QString, 0x00015001, uint(1), 0,

       0        // eod
};

Q_CONSTINIT const QMetaObject OndineSceneIndex::staticMetaObject = { {
    QMetaObject::SuperData::link<QObject::staticMetaObject>(),
    qt_meta_stringdata_ZN16OndineSceneIndexE.offsetsAndSizes,
    qt_meta_data_ZN16OndineSceneIndexE,
    qt_static_metacall,
    nullptr,
    qt_metaTypeArray<
        // property 'sceneDir'
        QUrl,
        // property 'generation'
        int,
        // property 'hash'
        QString,
        // property 'layers'
        QVariantList,
        // property 'layerUrl'
        QUrl,
        // property 'background'
        QString,
        // property 'error'
        QString,
        // Q_OBJECT / Q_GADGET
        OndineSceneIndex,
        // method 'sceneDirChanged'
        void,
        // method 'manifestChanged'
        void
    >,
    nullptr
} };

void OndineSceneIndex::qt_static_metacall(QObject *_o, QMetaObject::Call _c, int _id, void **_a)
{
    auto *_t = static_cast<OndineSceneIndex *>(_o);
    if (_c == QMetaObject::InvokeMetaMethod) {
        switch (_id) {
        case 0: _t->sceneDirChanged(); break;
        case 1: _t->manifestChanged(); break;
        default: ;
        }
    }
    if (_c == QMetaObject::IndexOfMethod) {
        int *result = reinterpret_cast<int *>(_a[0]);
        {
            using _q_method_type = void (OndineSceneIndex::*)();
            if (_q_method_type _q_method = &OndineSceneIndex::sceneDirChanged; *reinterpret_cast<_q_method_type *>(_a[1]) == _q_method) {
                *result = 0;
                return;
            }
        }
        {
            using _q_method_type = void (OndineSceneIndex::*)();
            if (_q_method_type _q_method = &OndineSceneIndex::manifestChanged; *reinterpret_cast<_q_method_type *>(_a[1]) == _q_method) {
                *result = 1;
                return;
            }
        }
    }
    if (_c == QMetaObject::ReadProperty) {
        void *_v = _a[0];
        switch (_id) {
        case 0: *reinterpret_cast< QUrl*>(_v) = _t->sceneDir(); break;
        case 1: *reinterpret_cast< int*>(_v) = _t->generation(); break;
        case 2: *reinterpret_cast< QString*>(_v) = _t->hash(); break;
        case 3: *reinterpret_cast< QVariantList*>(_v) = _t->layers(); break;
        case 4: *reinterpret_cast< QUrl*>(_v) = _t->layerUrl(); break;
        case 5: *reinterpret_cast< QString*>(_v) = _t->background(); break;
        case 6: *reinterpret_cast< QString*>(_v) = _t->error(); break;
        default: break;
        }
    }
    if (_c == QMetaObject::WriteProperty) {
        void *_v = _a[0];
        switch (_id) {
        case 0: _t->setSceneDir(*reinterpret_cast< QUrl*>(_v)); break;
        default: break;
        }
    }
}

const QMetaObject *OndineSceneIndex::metaObject() const
{
    return QObject::d_ptr->metaObject ? QObject::d_ptr->dynamicMetaObject() : &staticMetaObject;
}

void *OndineSceneIndex::qt_metacast(const char *_clname)
{
    if (!_clname) return nullptr;
    if (!strcmp(_clname, qt_meta_stringdata_ZN16OndineSceneIndexE.stringdata0))
        return static_cast<void*>(this);
    return QObject::qt_metacast(_clname);
}

int OndineSceneIndex::qt_metacall(QMetaObject::Call _c, int _id, void **_a)
{
    _id = QObject::qt_metacall(_c, _id, _a);
    if (_id < 0)
        return _id;
    if (_c == QMetaObject::InvokeMetaMethod) {
        if (_id < 2)
            qt_static_metacall(this, _c, _id, _a);
        _id -= 2;
    }
    if (_c == QMetaObject::RegisterMethodArgumentMetaType) {
        if (_id < 2)
            *reinterpret_cast<QMetaType *>(_a[0]) = QMetaType();
        _id -= 2;
    }
    if (_c == QMetaObject::ReadProperty || _c == QMetaObject::WriteProperty
            || _c == QMetaObject::ResetProperty || _c == QMetaObject::BindableProperty
            || _c == QMetaObject::RegisterPropertyMetaType) {
        qt_static_metacall(this, _c, _id, _a);
        _id -= 7;
    }
    return _id;
}

// SIGNAL 0
void OndineSceneIndex::sceneDirChanged()
{
    QMetaObject::activate(this, &staticMetaObject, 0, nullptr);
}

// SIGNAL 1
void OndineSceneIndex::manifestChanged()
{
    QMetaObject::activate(this, &staticMetaObject, 1, nullptr);
}
QT_WARNING_POP
