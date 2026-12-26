#include "scene_index.h"

#include <QDir>
#include <QFile>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>

namespace {
constexpr int kPollMs = 500;
} // namespace

OndineSceneIndex::OndineSceneIndex(QObject *parent)
    : QObject(parent)
{
    m_poll.setInterval(kPollMs);
    connect(&m_poll, &QTimer::timeout, this, &OndineSceneIndex::refresh);
    m_poll.start();
}

void OndineSceneIndex::setSceneDir(const QUrl &dir)
{
    if (dir == m_sceneDir) {
        return;
    }
    m_sceneDir = dir;
    emit sceneDirChanged();
    refresh();
}

void OndineSceneIndex::refresh()
{
    if (m_sceneDir.isEmpty()) {
        return;
    }

    const QString directory = m_sceneDir.toLocalFile();
    QFile file(QDir(directory).filePath(QStringLiteral("manifest.json")));
    if (!file.open(QIODevice::ReadOnly)) {
        const QString error = QStringLiteral("no manifest in %1").arg(directory);
        if (error != m_error) {
            m_error = error;
            emit manifestChanged();
        }
        return;
    }

    QJsonParseError parseError{};
    const QJsonDocument document = QJsonDocument::fromJson(file.readAll(), &parseError);
    if (parseError.error != QJsonParseError::NoError || !document.isObject()) {
        m_error = QStringLiteral("manifest.json is not valid JSON");
        emit manifestChanged();
        return;
    }

    const QJsonObject manifest = document.object();
    const QString hash = manifest.value(QStringLiteral("hash")).toString();
    const int generation = manifest.value(QStringLiteral("generation")).toInt(-1);
    if (hash.isEmpty() || generation < 0) {
        m_error = QStringLiteral("manifest.json lacks hash or generation");
        emit manifestChanged();
        return;
    }

    const QJsonArray layers = manifest.value(QStringLiteral("layers")).toArray();
    if (layers.isEmpty()) {
        m_error = QStringLiteral("manifest.json declares no layers");
        emit manifestChanged();
        return;
    }

    if (hash == m_hash && generation == m_generation) {
        return;
    }

    m_hash = hash;
    m_generation = generation;
    m_layers = layers.toVariantList();
    m_background = manifest.value(QStringLiteral("background")).toString();
    const QString firstLayer = layers.at(0).toObject().value(QStringLiteral("qml")).toString();
    m_layerUrl = QUrl::fromLocalFile(QDir(directory).filePath(firstLayer));
    m_error.clear();
    emit manifestChanged();
}
