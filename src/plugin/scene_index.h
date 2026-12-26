#pragma once

#include <QObject>
#include <QString>
#include <QTimer>
#include <QUrl>
#include <QVariantList>
#include <QtQml/qqml.h>

/// Watches a built scene directory and publishes its manifest. QML cannot read
/// files with XMLHttpRequest by default, so the manifest is parsed here and the
/// host only ever sees ready-made URLs.
class OndineSceneIndex : public QObject {
    Q_OBJECT
    QML_NAMED_ELEMENT(SceneIndex)

    Q_PROPERTY(QUrl sceneDir READ sceneDir WRITE setSceneDir NOTIFY sceneDirChanged)
    Q_PROPERTY(int generation READ generation NOTIFY manifestChanged)
    Q_PROPERTY(QString hash READ hash NOTIFY manifestChanged)
    Q_PROPERTY(QVariantList layers READ layers NOTIFY manifestChanged)
    Q_PROPERTY(QUrl layerUrl READ layerUrl NOTIFY manifestChanged)
    Q_PROPERTY(QString background READ background NOTIFY manifestChanged)
    Q_PROPERTY(QString error READ error NOTIFY manifestChanged)

public:
    explicit OndineSceneIndex(QObject *parent = nullptr);

    QUrl sceneDir() const { return m_sceneDir; }
    void setSceneDir(const QUrl &dir);

    int generation() const { return m_generation; }
    QString hash() const { return m_hash; }
    QVariantList layers() const { return m_layers; }
    QUrl layerUrl() const { return m_layerUrl; }
    QString background() const { return m_background; }
    QString error() const { return m_error; }

signals:
    void sceneDirChanged();
    void manifestChanged();

private:
    void refresh();

    QTimer m_poll;
    QUrl m_sceneDir;
    int m_generation = -1;
    QString m_hash;
    QVariantList m_layers;
    QUrl m_layerUrl;
    QString m_background;
    QString m_error;
};
