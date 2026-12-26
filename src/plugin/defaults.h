#pragma once

#include <QObject>
#include <QString>
#include <QUrl>
#include <QtQml/qqml.h>

/// Paths every Ondine component agrees on. There is exactly one copy of this
/// logic so the daemon, the compiler and the wallpaper never disagree about
/// where the socket and the built scene live.
class OndineDefaults : public QObject {
    Q_OBJECT
    QML_NAMED_ELEMENT(Defaults)
    QML_SINGLETON

    Q_PROPERTY(QString socketPath READ socketPath CONSTANT)
    Q_PROPERTY(QUrl sceneDir READ sceneDir CONSTANT)
    Q_PROPERTY(QUrl endpoint READ endpoint CONSTANT)

public:
    explicit OndineDefaults(QObject *parent = nullptr);

    static QString resolveSocketPath();
    static QString resolveSceneDir();
    static QString resolveEndpoint();

    QString socketPath() const { return resolveSocketPath(); }
    QUrl sceneDir() const { return QUrl::fromLocalFile(resolveSceneDir()); }
    QUrl endpoint() const { return QUrl(resolveEndpoint()); }
};
