#pragma once

#include <QByteArray>
#include <QImage>
#include <QLocalSocket>
#include <QMutex>
#include <QObject>
#include <QQuickImageProvider>
#include <QString>
#include <QTimer>
#include <QtQml/qqml.h>

/// Holds the two solved fields and hands them to QML as images.
///
/// The wire is eight bits per channel and so are these textures, which is not a
/// shortcut: Qt renders an item into an RGBA8 layer before a ShaderEffect may
/// sample it, so anything wider would be rounded on the way in anyway. The
/// scene language and the daemon both know the range a byte stands for
/// (`ondine_proto::FROND_RANGE`, `WATER_RANGE`) and the shader decodes it.
class OndineFieldStore : public QQuickImageProvider {
public:
    OndineFieldStore();

    QImage requestImage(const QString &id, QSize *size, const QSize &requested) override;
    void put(const QString &id, const QImage &image);

private:
    QMutex m_lock;
    QImage m_fronds;
    QImage m_water;
};

/// Reads the daemon's frame stream over a local socket and exposes the six
/// channels and the four sky values to QML. The Plasma package is static, so
/// live state has to arrive through a native type rather than through files on
/// disk.
class OndineBridge : public QObject {
    Q_OBJECT
    QML_ELEMENT

    Q_PROPERTY(QString socketPath READ socketPath WRITE setSocketPath NOTIFY socketPathChanged)
    Q_PROPERTY(bool connected READ connected NOTIFY connectedChanged)
    Q_PROPERTY(QString status READ status NOTIFY statusChanged)
    Q_PROPERTY(double frameTime READ frameTime NOTIFY channelsChanged)
    Q_PROPERTY(double energy READ energy NOTIFY channelsChanged)
    Q_PROPERTY(double reach READ reach NOTIFY channelsChanged)
    Q_PROPERTY(double phase READ phase NOTIFY channelsChanged)
    Q_PROPERTY(double spread READ spread NOTIFY channelsChanged)
    Q_PROPERTY(double tint READ tint NOTIFY channelsChanged)
    Q_PROPERTY(double glow READ glow NOTIFY channelsChanged)
    Q_PROPERTY(double moonPhase READ moonPhase NOTIFY channelsChanged)
    Q_PROPERTY(double moonHeight READ moonHeight NOTIFY channelsChanged)
    Q_PROPERTY(double sunHeight READ sunHeight NOTIFY channelsChanged)
    Q_PROPERTY(double cloud READ cloud NOTIFY channelsChanged)
    Q_PROPERTY(double palette READ palette NOTIFY channelsChanged)
    Q_PROPERTY(bool hasFields READ hasFields NOTIFY fieldsChanged)
    Q_PROPERTY(int fieldRevision READ fieldRevision NOTIFY fieldsChanged)

public:
    explicit OndineBridge(QObject *parent = nullptr);

    static QString defaultSocketPath();

    QString socketPath() const { return m_socketPath; }
    void setSocketPath(const QString &path);

    bool connected() const;
    QString status() const { return m_status; }
    double frameTime() const { return m_time; }
    double energy() const { return m_channels[0]; }
    double reach() const { return m_channels[1]; }
    double phase() const { return m_channels[2]; }
    double spread() const { return m_channels[3]; }
    double tint() const { return m_channels[4]; }
    double glow() const { return m_channels[5]; }
    double moonPhase() const { return m_extras[0]; }
    double moonHeight() const { return m_extras[1]; }
    double sunHeight() const { return m_extras[2]; }
    double cloud() const { return m_extras[3]; }
    double palette() const { return m_extras[4]; }
    bool hasFields() const { return !m_fronds.isNull() || !m_water.isNull(); }
    int fieldRevision() const { return m_fieldRevision; }

    /// Adds the image provider the fields are read through. QML calls this once
    /// the bridge exists, before any image asks for `image://ondine/...`.
    Q_INVOKABLE void installFields();

signals:
    void fieldsChanged();
    void socketPathChanged();
    void connectedChanged();
    void statusChanged();
    void channelsChanged();

private:
    void connectToDaemon();
    void scheduleReconnect();
    void readFrames();
    void setStatus(const QString &status);
    /// Bytes the message at the front of the buffer needs, or -1 for "not yet".
    int frameLen(const QByteArray &buffer) const;

    QLocalSocket *m_socket = nullptr;
    QTimer m_reconnect;
    QByteArray m_buffer;
    QString m_socketPath;
    QString m_status;
    double m_time = 0.0;
    double m_channels[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
    double m_extras[5] = {0.0, 0.0, 0.0, 0.0, 0.5};
    QImage m_fronds;
    QImage m_water;
    OndineFieldStore *m_fields = nullptr;
    int m_fieldRevision = 0;
};
