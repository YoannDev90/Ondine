#pragma once

#include <QByteArray>
#include <QLocalSocket>
#include <QObject>
#include <QString>
#include <QTimer>
#include <QtQml/qqml.h>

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

signals:
    void socketPathChanged();
    void connectedChanged();
    void statusChanged();
    void channelsChanged();

private:
    void connectToDaemon();
    void scheduleReconnect();
    void readFrames();
    void setStatus(const QString &status);

    QLocalSocket *m_socket = nullptr;
    QTimer m_reconnect;
    QByteArray m_buffer;
    QString m_socketPath;
    QString m_status;
    double m_time = 0.0;
    double m_channels[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
    double m_extras[4] = {0.0, 0.0, 0.0, 0.0};
};
