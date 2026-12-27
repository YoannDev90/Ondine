#include "defaults.h"

#include <QDir>

namespace {
QString homeDir()
{
    return QString::fromLocal8Bit(qgetenv("HOME"));
}
} // namespace

OndineDefaults::OndineDefaults(QObject *parent)
    : QObject(parent)
{
}

QString OndineDefaults::resolveSocketPath()
{
    const QString runtimeDir = QString::fromLocal8Bit(qgetenv("XDG_RUNTIME_DIR"));
    if (!runtimeDir.isEmpty()) {
        return runtimeDir + QStringLiteral("/ondine.sock");
    }
    return QStringLiteral("/tmp/ondine.sock");
}

QString OndineDefaults::resolveDataDir()
{
    QString dataDir = QString::fromLocal8Bit(qgetenv("XDG_DATA_HOME"));
    if (dataDir.isEmpty()) {
        const QString home = homeDir();
        dataDir = home.isEmpty() ? QStringLiteral(".local/share") : home + QStringLiteral("/.local/share");
    }
    return dataDir;
}

QString OndineDefaults::resolveSceneDir()
{
    return QDir::cleanPath(resolveDataDir() + QStringLiteral("/ondine/current/build"));
}

QString OndineDefaults::resolveEndpoint()
{
    return QStringLiteral("http://127.0.0.1:7676");
}
