#include "bridge.h"

#include <QtEndian>

#include <cmath>
#include <cstring>

namespace {
constexpr quint32 kMagic = 0x49444e4f; // "ONDI", little-endian
constexpr quint16 kSchema = 4;
constexpr quint16 kChannels = 6;
constexpr quint16 kExtras = 5;
constexpr int kHeaderLen = 16;
constexpr int kValuesLen = (kChannels + kExtras) * 4;
constexpr int kShapeLen = 8;
constexpr int kBaseLen = kHeaderLen + kValuesLen + kShapeLen;
// Nothing a scene can ask for comes close; a larger shape is a protocol slip,
// not a frame to wait for.
constexpr int kMaxCells = 1 << 20;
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

int OndineBridge::frameLen(const QByteArray &buffer) const
{
    if (buffer.size() < kBaseLen) {
        return -1;
    }
    const auto *data = reinterpret_cast<const uchar *>(buffer.constData());
    const quint32 magic = qFromLittleEndian<quint32>(data);
    const quint16 schema = qFromLittleEndian<quint16>(data + 4);
    const quint16 channels = qFromLittleEndian<quint16>(data + 6);
    if (magic != kMagic || schema != kSchema || channels != kChannels) {
        return 0;
    }
    const int nodes = qFromLittleEndian<quint16>(data + kHeaderLen + kValuesLen);
    const int stems = qFromLittleEndian<quint16>(data + kHeaderLen + kValuesLen + 2);
    const int columns = qFromLittleEndian<quint16>(data + kHeaderLen + kValuesLen + 4);
    const int rows = qFromLittleEndian<quint16>(data + kHeaderLen + kValuesLen + 6);
    const int cells = nodes * stems + columns * rows;
    if (cells < 0 || cells > kMaxCells) {
        return 0;
    }
    return kBaseLen + cells * 4;
}

void OndineBridge::readFrames()
{
    m_buffer.append(m_socket->readAll());

    for (;;) {
        const int needed = frameLen(m_buffer);
        if (needed == 0) {
            m_buffer.clear();
            setStatus(QStringLiteral("protocol mismatch"));
            return;
        }
        if (needed < 0 || m_buffer.size() < needed) {
            return;
        }

        const auto *data = reinterpret_cast<const uchar *>(m_buffer.constData());
        m_time = qFromLittleEndian<double>(data + 8);
        for (int index = 0; index < kChannels; ++index) {
            m_channels[index] =
                static_cast<double>(qFromLittleEndian<float>(data + kHeaderLen + index * 4));
        }
        for (int index = 0; index < kExtras; ++index) {
            m_extras[index] = static_cast<double>(
                qFromLittleEndian<float>(data + kHeaderLen + (kChannels + index) * 4));
        }

        const int nodes = qFromLittleEndian<quint16>(data + kHeaderLen + kValuesLen);
        const int stems = qFromLittleEndian<quint16>(data + kHeaderLen + kValuesLen + 2);
        const int columns = qFromLittleEndian<quint16>(data + kHeaderLen + kValuesLen + 4);
        const int rows = qFromLittleEndian<quint16>(data + kHeaderLen + kValuesLen + 6);

        int offset = kBaseLen;
        bool fields = false;
        if (nodes > 0 && stems > 0) {
            m_fronds = QImage(data + offset, nodes, stems, nodes * 4, QImage::Format_RGBA8888).copy();
            offset += nodes * stems * 4;
            fields = true;
        } else {
            m_fronds = QImage();
        }
        if (columns > 0 && rows > 0) {
            m_water =
                QImage(data + offset, columns, rows, columns * 4, QImage::Format_RGBA8888).copy();
            fields = true;
        } else {
            m_water = QImage();
        }
        if (fields && m_fields != nullptr) {
            m_fields->put(QStringLiteral("fronds"), m_fronds);
            m_fields->put(QStringLiteral("water"), m_water);
            ++m_fieldRevision;
            emit fieldsChanged();
        }

        m_buffer.remove(0, needed);
        emit channelsChanged();
    }
}

void OndineBridge::installFields()
{
    if (m_fields != nullptr) {
        return;
    }
    QQmlEngine *engine = qmlEngine(this);
    if (engine == nullptr) {
        return;
    }
    m_fields = new OndineFieldStore;
    // The engine takes ownership.
    engine->addImageProvider(QStringLiteral("ondine"), m_fields);
}

OndineFieldStore::OndineFieldStore()
    : QQuickImageProvider(QQuickImageProvider::Image)
{
}

void OndineFieldStore::put(const QString &id, const QImage &image)
{
    QMutexLocker lock(&m_lock);
    if (id == QLatin1String("fronds")) {
        m_fronds = image;
    } else if (id == QLatin1String("water")) {
        m_water = image;
    }
}

QImage OndineFieldStore::requestImage(const QString &id, QSize *size, const QSize &requested)
{
    QMutexLocker lock(&m_lock);
    const QString name = id.section(QLatin1Char('?'), 0, 0);
    QImage image = name == QLatin1String("fronds") ? m_fronds : m_water;
    if (size != nullptr) {
        *size = image.size();
    }
    if (image.isNull()) {
        // One transparent texel rather than nothing: a ShaderEffect handed an
        // unbound sampler reads undefined values, and a scene that samples one
        // can disappear altogether. Zero means "no node has moved".
        QImage blank(1, 1, QImage::Format_RGBA8888);
        blank.fill(Qt::transparent);
        if (size != nullptr) {
            *size = blank.size();
        }
        return blank;
    }
    if (requested.isValid() && requested != image.size()) {
        image = image.scaled(requested, Qt::IgnoreAspectRatio, Qt::FastTransformation);
    }
    return image;
}
