#pragma once

#include <QFileSystemWatcher>
#include <QObject>
#include <QString>
#include <QVariantList>
#include <QtQml/qqml.h>

/// The scenes the wallpaper selector offers: every scene `ondine activate` (or
/// `ondine scenes install`) has built, with the thumbnail rendered next to it.
///
/// QML cannot list a directory portably, and it must not guess paths, so the
/// scanning lives here and the gallery only sees plain file URLs.
class OndineSceneLibrary : public QObject {
    Q_OBJECT
    QML_NAMED_ELEMENT(SceneLibrary)
    QML_SINGLETON

    /// One entry per scene: `name`, `preview` (may be empty), `subtitle` (the
    /// signals it reacts to, may be empty).
    Q_PROPERTY(QVariantList scenes READ scenes NOTIFY scenesChanged)
    Q_PROPERTY(QString directory READ directory NOTIFY scenesChanged)
    /// Name of the scene `ondine activate` made current, or empty.
    Q_PROPERTY(QString activeScene READ activeScene NOTIFY scenesChanged)

public:
    explicit OndineSceneLibrary(QObject *parent = nullptr);

    QVariantList scenes() const { return m_scenes; }
    QString directory() const { return m_directory; }
    QString activeScene() const { return m_activeScene; }

    /// Re-scans the scene directory; called by the file watcher and by the page.
    Q_INVOKABLE void reload();

signals:
    void scenesChanged();

private:
    void watch();

    QVariantList m_scenes;
    QString m_directory;
    QString m_activeScene;
    QFileSystemWatcher m_watcher;
};
