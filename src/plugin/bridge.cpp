#include "bridge.h"

#include <QtEndian>

#include <cmath>
#include <cstring>

namespace {
constexpr quint32 kMagic = 0x49444e4f; // "ONDI", little-endian
constexpr quint16 kSchema = 2;
constexpr quint16 kChannels = 6;
constexpr quint16 kExtras = 4;
constexpr int kHeaderLen = 16;
constexpr int kFrameLen = kHeaderLen + (kChannels + kExtras) * 4;
constexpr int kReconnectMs = 2000;
} // namespace

OndineBridge::OndineBridge(QObject *parent)
    : QObject(parent)
    , m_socket(new QLocalSocket(this))
    , m_socketPath(defaultSocketPath())
    , m_status(QStringLiteral("connecting"))
{
    m_reconnect.setSingleShot(true);
    m_reconnect.setInterval(kReconnectMs);

    connect(m_socket, &QLocalSocket::connected, this, [this] {
        setStatus(QStringLiteral("connected"));
        emit connectedChanged();
    });
    connect(m_socket, &QLocalSocket::disconnected, this, [this] {
        setStatus(QStringLiteral("disconnected"));
        emit connectedChanged();
        scheduleReconnect();
    });
    connect(m_socket, &QLocalSocket::readyRead, this, &OndineBridge::readFrames);
    connect(m_socket, &QLocalSocket::errorOccurred, this, [this] {
        setStatus(m_socket->errorString());
        emit connectedChanged();
        scheduleReconnect();
    });
    connect(&m_reconnect, &QTimer::timeout, this, &OndineBridge::connectToDaemon);

    connectToDaemon();
}

QString OndineBridge::defaultSocketPath()
{
    const QByteArray runtimeDir = qgetenv("XDG_RUNTIME_DIR");
    if (!runtimeDir.isEmpty()) {
        return QString::fromLocal8Bit(runtimeDir) + QStringLiteral("/ondine.sock");
    }
    return QStringLiteral("/tmp/ondine.sock");
}

void OndineBridge::setSocketPath(const QString &path)
{
    if (path == m_socketPath) {
        return;
    }
    m_socketPath = path;
    emit socketPathChanged();
    m_socket->abort();
    m_buffer.clear();
    connectToDaemon();
}

bool OndineBridge::connected() const
{
    return m_socket->state() == QLocalSocket::ConnectedState;
}

void OndineBridge::connectToDaemon()
{
    if (m_socket->state() != QLocalSocket::UnconnectedState) {
        return;
    }
    m_buffer.clear();
    m_socket->connectToServer(m_socketPath);
}

void OndineBridge::scheduleReconnect()
{
    if (!m_reconnect.isActive()) {
        m_reconnect.start();
    }
}

void OndineBridge::setStatus(const QString &status)
{
    if (status == m_status) {
        return;
    }
    m_status = status;
    emit statusChanged();
}

void OndineBridge::readFrames()
{
    m_buffer.append(m_socket->readAll());

    while (m_buffer.size() >= kFrameLen) {
        const auto *data = reinterpret_cast<const uchar *>(m_buffer.constData());
        const quint32 magic = qFromLittleEndian<quint32>(data);
        const quint16 schema = qFromLittleEndian<quint16>(data + 4);
        const quint16 channels = qFromLittleEndian<quint16>(data + 6);
        if (magic != kMagic || schema != kSchema || channels != kChannels) {
            m_buffer.clear();
            setStatus(QStringLiteral("protocol mismatch"));
            return;
        }

        m_time = qFromLittleEndian<double>(data + 8);
        for (int index = 0; index < kChannels; ++index) {
            m_channels[index] =
                static_cast<double>(qFromLittleEndian<float>(data + kHeaderLen + index * 4));
        }
        for (int index = 0; index < kExtras; ++index) {
            m_extras[index] = static_cast<double>(
                qFromLittleEndian<float>(data + kHeaderLen + (kChannels + index) * 4));
        }
        m_buffer.remove(0, kFrameLen);
        emit channelsChanged();
    }
}
