#include "scene_library.h"
#include "defaults.h"

#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QRegularExpression>
#include <QStringList>
#include <QUrl>
#include <QVariantMap>

namespace {
/// A scene is offered only once it has been built: the host reads
/// `build/manifest.json`, and a directory without one would render nothing.
bool isBuilt(const QDir &sceneDir)
{
    return QFileInfo::exists(sceneDir.filePath(QStringLiteral("build/manifest.json")));
}

/// The signals a scene reacts to, for the second line of its tile. The source
/// is plain text and `on <signal>` is the only place a rule names one, so three
/// of them are enough to say what the scene is about.
QString signalsOf(const QDir &sceneDir)
{
    QFile source(sceneDir.filePath(QStringLiteral("scene.ond")));
    if (!source.open(QIODevice::ReadOnly | QIODevice::Text)) {
        return {};
    }
    const QString text = QString::fromUtf8(source.readAll());
    static const QRegularExpression rule(QStringLiteral("\\bon\\s+([A-Za-z_][A-Za-z0-9_.]*)"));
    QStringList names;
    QRegularExpressionMatchIterator matches = rule.globalMatch(text);
    while (matches.hasNext()) {
        const QString name = matches.next().captured(1);
        if (!names.contains(name)) {
            names.append(name);
        }
        if (names.size() == 3) {
            break;
        }
    }
    return names.join(QStringLiteral(" \u00b7 "));
}
} // namespace

OndineSceneLibrary::OndineSceneLibrary(QObject *parent)
    : QObject(parent)
{
    m_directory = OndineDefaults::resolveDataDir() + QStringLiteral("/ondine/scenes");
    watch();
    reload();
}

void OndineSceneLibrary::watch()
{
    // Watching the directory itself is enough: scenes are added as
    // subdirectories, and a fresh build rewrites files inside them.
    if (QFileInfo::exists(m_directory) && !m_watcher.directories().contains(m_directory)) {
        m_watcher.addPath(m_directory);
    } else if (!QFileInfo::exists(m_directory) && m_watcher.directories().contains(m_directory)) {
        m_watcher.removePath(m_directory);
    }
    connect(&m_watcher, &QFileSystemWatcher::directoryChanged, this, &OndineSceneLibrary::reload,
            Qt::UniqueConnection);
}

void OndineSceneLibrary::reload()
{
    watch();

    QVariantList scenes;
    const QDir root(m_directory);
    const QStringList names = root.entryList(QDir::Dirs | QDir::NoDotAndDotDot, QDir::Name);
    for (const QString &name : names) {
        if (name.startsWith(QLatin1Char('.'))) {
            continue;
        }
        const QDir sceneDir(root.filePath(name));
        if (!isBuilt(sceneDir)) {
            continue;
        }
        // The thumbnail is optional: the gallery draws a name-only tile for a
        // scene that was activated without one.
        const QFileInfo preview(sceneDir.filePath(QStringLiteral("preview.png")));
        QVariantMap entry;
        entry.insert(QStringLiteral("name"), name);
        entry.insert(QStringLiteral("preview"),
                     preview.isFile() ? QUrl::fromLocalFile(preview.absoluteFilePath()).toString()
                                      : QString());
        entry.insert(QStringLiteral("subtitle"), signalsOf(sceneDir));
        scenes.append(entry);
    }

    // `current` is a relative symlink to `scenes/<name>`; its target is the
    // scene the daemon evaluates.
    const QString link = OndineDefaults::resolveDataDir() + QStringLiteral("/ondine/current");
    QString active;
    if (QFileInfo(link).isSymLink()) {
        active = QFileInfo(QFileInfo(link).symLinkTarget()).fileName();
    }

    if (scenes == m_scenes && active == m_activeScene) {
        return;
    }
    m_scenes = scenes;
    m_activeScene = active;
    emit scenesChanged();
}
