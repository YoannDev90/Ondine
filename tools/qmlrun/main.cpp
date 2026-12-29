// Minimal QML runtime: the `qml` tool is not shipped by every distribution, so
// the preview and the QML tests use this instead. Understands `-I <path>`, the
// platform options QGuiApplication parses itself, and an `Item` root, which is
// put in a window of the item's own size.

#include <QFileInfo>
#include <QGuiApplication>
#include <QQmlComponent>
#include <QQmlEngine>
#include <QQuickItem>
#include <QQuickWindow>
#include <QUrl>

#include <cstdio>

int main(int argc, char *argv[])
{
    // Before the application object: ondine probes this to tell a Qt 6 runner
    // from the Qt 5 `qml`, and that must work without a display.
    for (int i = 1; i < argc; ++i) {
        if (qstrcmp(argv[i], "--version") == 0) {
            printf("qmlrun (Qt %s)\n", qVersion());
            return 0;
        }
    }

    QGuiApplication app(argc, argv);

    QQmlEngine engine;
    // `Qt.quit()` and `Qt.exit()` emit engine signals that only the stock tools
    // connect; without this the render finishes and then waits forever.
    QObject::connect(&engine, &QQmlEngine::quit, &app, &QCoreApplication::quit);
    QObject::connect(&engine, &QQmlEngine::exit, &app, [](int code) {
        QCoreApplication::exit(code);
    });
    QString file;
    const QStringList args = QCoreApplication::arguments().mid(1);
    for (int i = 0; i < args.size(); ++i) {
        const QString &arg = args.at(i);
        if (arg == "-I" && i + 1 < args.size()) {
            engine.addImportPath(args.at(++i));
        } else if ((arg == "--platform" || arg == "-platform") && i + 1 < args.size()) {
            ++i;
        } else if (!arg.startsWith(QLatin1Char('-'))) {
            file = arg;
        }
    }
    if (file.isEmpty()) {
        qCritical("qmlrun: usage: qmlrun [-I import] <file.qml>");
        return 2;
    }

    QQmlComponent component(&engine, QUrl::fromLocalFile(QFileInfo(file).absoluteFilePath()));
    QObject *object = component.create();
    if (object == nullptr) {
        qCritical("%s", qPrintable(component.errorString()));
        return 2;
    }

    if (auto *window = qobject_cast<QQuickWindow *>(object)) {
        window->show();
        return app.exec();
    }
    if (auto *item = qobject_cast<QQuickItem *>(object)) {
        QQuickWindow window;
        if (item->width() > 0 && item->height() > 0) {
            window.resize(item->width(), item->height());
        }
        item->setParentItem(window.contentItem());
        window.show();
        return app.exec();
    }

    qCritical("qmlrun: the root object is neither a Window nor an Item");
    return 2;
}
