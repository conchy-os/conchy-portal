# Conchy Portal

Когда приложение просит открыть файл, сделать снимок или показать экран на встрече, запрос проходит через `xdg-desktop-portal`. Conchy передаёт его нужному компоненту рабочего стола. На снимке Draw открывает доску через диалог Files.

[Conchy OS](https://github.com/conchy-os/conchy-os) · [Файлы](https://github.com/conchy-os/conchy-files) · [Оболочка](https://github.com/conchy-os/conchy-shell) · [Скриншоты](https://github.com/conchy-os/conchy-shot)

![Выбор файла Launch.excalidraw в диалоге открытия Draw](docs/media/picker.jpg)

## Поддерживаемые интерфейсы

Служба `org.freedesktop.impl.portal.desktop.conchy` работает без собственного окна. [Маршрутизация](data/conchy-portals.conf) и [описание бэкенда](data/conchy.portal) определяют, какие запросы она принимает. [Журнал решений](PLAN.md) объясняет архитектуру.

| Интерфейс | Где живёт UI / бэкенд | Состояние |
|---|---|---|
| Settings (тема, акцент, контраст, курсор…) | демон + `conchy-config` | работает (реактивные сигналы проверены с `xdg-desktop-portal`) |
| Screenshot, PickColor | `conchy-wm`, `conchy-shot --portal-output` | работает (проверено интерактивно и через `org.gnome.Shell.Screenshot`) |
| FileChooser | `conchy-files` (`org.conchy.Portal.FilesHost`) | работает (открытие, сохранение, отмена проверены в `conchy-wm`) |
| AppChooser | `conchy-files` | работает (выбор `.desktop`, `last_choice`, отмена) |
| Access | `conchy-shell` (`org.conchy.Portal.ShellHost`) | работает (диалоги доступа и разрешений скриншота) |
| ScreenCast | пикер в `conchy-shell`, PipeWire-потоки — `org.gnome.Mutter.ScreenCast` в `conchy-wm` | работает (включено в `conchy.portal` / `conchy-portals.conf`; создание PipeWire-потока и `restore_token` проверены в изоляции) |
| Inhibit | демон → `org.freedesktop.ScreenSaver` (`conchy-wm` / `conchy-idle`) | работает (включено в конфиге; блокирует и отпускает `conchy-idle` при активном/закрытом ингибиторе) |
| Notification | демон → `org.freedesktop.Notifications` (`conchy-shell`) | работает (включено в конфиге; доставка и удаление проверены через `xdg-desktop-portal`) |

### Матрица проверки порталов (`conchy.portal` + `conchy-portals.conf`)

- `conchy-portals.conf` маршрутизирует все 8 поддерживаемых десктопных интерфейсов в `conchy;` без зависимостей от `gnome` и `gtk`.
- Интеграционный прогон в изолированной сессии (`conchy-wm` + `conchy-shell` + `conchy-files` + `conchy-shot` + `conchy-idle` + `/usr/libexec/xdg-desktop-portal`): все 8 интерфейсов отвечают через фронтенд `org.freedesktop.portal.Desktop`.
- **Замечание о `Screencast` в композиторе:** в `conchy-wm` исправлен feature-gate `#[cfg(feature = "screencast")]` (ранее код ошибочно проверял legacy-имя `xdp-gnome-screencast` и отключался при сборке со стандартными фичами).

```
crates/proto    # типы и константы протокола демон ↔ хосты (без zbus/tokio/gpui)
crates/daemon   # бинарь xdg-desktop-portal-conchy
data/           # .portal, D-Bus .service, conchy-portals.conf
scripts/        # dev-install.sh, private-bus.sh, e2e-env.sh, e2e/*.py
packaging/void  # шаблон xbps-src (не проверен сборкой)
```

## Разработка

```sh
cargo test                      # тесты демона на p2p-соединениях zbus (без xdp и композитора)
cargo clippy --all-targets
```

Для ручной установки служебных файлов есть [dev-install.sh](scripts/dev-install.sh). Он меняет `~/.local` и `~/.config`.

Изолированная проверка с настоящим `xdg-desktop-portal` на приватной шине:
`source scripts/e2e-env.sh debug` (поднимает шину, xdp и демон с `XDG_CURRENT_DESKTOP=conchy`).
Скрипты в `scripts/e2e/` — это интеграционные проверки; **те из них, что шлют клавиши через
`hyprctl`, нажимают их в живой сессии**, запускайте осознанно.

Зависит по path от соседних репозиториев (`../conchy-config` — парсер темы). Хосты UI зависят
от `crates/proto` по path из `conchy-files` и `conchy-shell`.
