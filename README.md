# ThemeBuilder

## 🎨 Изображение → Цветовая схема → Готовые конфиги

**ThemeBuilder** — инструмент на Rust для автоматической генерации цветовых схем из изображений и применения их к шаблонам конфигурационных файлов. Идеально подходит для создания согласованных тем оформления на основе обоев или любых других изображений.

## ✨ Особенности

- **Автоматический анализ изображений** — извлекает доминирующие цвета из JPEG, PNG, GIF
- **Material Design 3** — генерирует схемы в соответствии с Material Design Guidelines
- **6 вариантов схем** — TonalSpot, Monochrome, Neutral, Vibrant, Content, Fidelity
- **Гибкие шаблоны** — подстановка цветов в любые конфигурационные файлы
- **Кэширование** — не пересчитывает цвета для неизмененных изображений
- **Контрастность** — поддержка уровней контраста от -1.0 до 1.0
- **Подсветка в терминале** — цветной вывод схем для предпросмотра

## 🚀 Быстрый старт

### Установка

```bash
# Клонируйте репозиторий
git clone https://github.com/yourusername/themebuilder.git
cd themebuilder

# Соберите проект
cargo build --release

# Или установите глобально
cargo install --path .
```

### Базовое использование

```bash
# Создать схему из изображения
themebuilder img wallpaper.jpg

# Предпросмотр схемы
themebuilder img wallpaper.jpg --print

# Обновить кэш схемы
themebuilder img wallpaper.jpg --update

# Использовать GIF
themebuilder gif animation.gif

# Настроить контрастность
themebuilder img wallpaper.jpg --contrast-lvl 0.5
```

## 📁 Структура проекта

```
themebuilder/
├── src/
│   ├── main.rs              # Основная логика приложения
│   ├── cli.rs               # Парсинг аргументов командной строки
│   ├── config.rs            # Конфигурация шаблонов
│   ├── processor.rs         # Обработка шаблонов
│   └── scheme/              # Генерация цветовых схем
│       ├── mod.rs
│       ├── scheme.rs        # Основная структура схемы
│       ├── color.rs         # Парные цвета
│       ├── palette.rs       # Палитры цветов
│       ├── scheme_color.rs  # Цветовые схемы
│       ├── surface_color.rs # Цвета поверхностей
│       ├── types.rs         # Типы (Variant)
│       └── utils.rs         # Вспомогательные функции
├── templates/               # Примеры шаблонов
├── config.toml.example      # Пример конфигурации
└── Cargo.toml
```

## ⚙️ Конфигурация

Создайте файл `~/.config/config.toml`:

```toml
# Глобальные разделители переменных в шаблонах
global_start_template_var = "{{"
global_end_template_var = "}}"

# Шаблоны конфигов
[[template]]
name = "alacritty"
template_path = "~/.config/themebuilder/templates/alacritty.yml"
config_path = "~/.config/alacritty/colors.yml"
local_start_template_var = "${{"  # Локальные разделители
local_end_template_var = "}}"

# Опциональные команды для выполнения до/посе обработки
before = ["alacritty", "--reload"]
after = ["notify-send", "Theme updated"]
```

### Пример шаблона Alacritty

```yaml
colors:
  primary:
    background: ${{surface}}
    foreground: ${{onSurface}}
    
  normal:
    black: ${{neutral1 0}}
    red: ${{error}}
    green: ${{primaryContainer}}
    blue: ${{secondary}}
```

## 🎨 Генерация схем

### Варианты цветовых схем

1. **TonalSpot** (по умолчанию) — акцентный цвет с тональными вариациями
2. **Monochrome** — черно-белая схема
3. **Neutral** — приглушенные, нейтральные цвета
4. **Vibrant** — яркие, насыщенные цвета
5. **Content** — оптимизировано для читаемости
6. **Fidelity** — максимально близко к исходным цветам

### Структура генерируемой схемы

```json
{
  "primary": "#6750A4",
  "onPrimary": "#FFFFFF",
  "primaryContainer": "#EADDFF",
  "onPrimaryContainer": "#21005D",
  "surface": "#FEF7FF",
  "onSurface": "#1C1B1F",
  "surfaceContainer": "#E6E0E9",
  "primary 0": "#000000",
  "primary 5": "#190D29",
  // ... и еще 100+ цветов
}
```

## 🔧 Расширенное использование

### CLI Аргументы

```bash
themebuilder [COMMAND] [OPTIONS]

Команды:
  img <path>    Обработать изображение
  gif <path>    Обработать GIF (первый кадр)

Опции:
  -c, --config <PATH>          Путь к конфигурационному файлу
  --contrast-lvl <VALUE>       Уровень контраста [-1.0..1.0]
  -p, --print                  Вывести схему в терминал
  -u, --update                 Обновить кэшированную схему
  -h, --help                   Показать справку
```

### Программное использование

```rust
use themebuilder::Scheme;

// Создание схемы из изображения
let scheme = Scheme::builder()
    .set_dark(true)
    .set_variant(Variant::TonalSpot)
    .set_contrast_level(0.3)?
    .build()?;

// Получение цветов
let primary = scheme.primary.color.base_color.unwrap().1; // HEX
```

## 📊 Алгоритм работы

1. **Извлечение цветов** — загрузка изображения и конвертация пикселей в HCT
2. **Биннинг** — группировка цветов по тону, оттенку и хроме
3. **Выбор seed цвета** — взвешенный выбор базового цвета
4. **Генерация палитр** — создание primary, secondary, tertiary палитр
5. **Создание схемы** — применение Material Design тональных маппингов
6. **Обработка шаблонов** — подстановка цветов в конфигурационные файлы

## 📦 Зависимости

- **image** — работа с изображениями
- **material-color-utilities-rs** — HCT цветовое пространство
- **clap** — парсинг аргументов командной строки
- **colored** — цветной вывод в терминал
- **serde** — сериализация/десериализация
- **toml** — парсинг конфигурационных файлов

## 🛠️ Разработка

### Сборка

```bash
# Дебажная сборка
cargo build

# Релизная сборка
cargo build --release

# Запуск тестов
cargo test

# Проверка линтером
cargo clippy
```

### Добавление нового формата шаблонов

1. Создайте пример шаблона в `templates/`
2. Обновите `config.toml.example`
3. Протестируйте с `--print` флагом

## 🤝 Вклад в проект

Приветствуются пулреквесты и обсуждения в Issues! Пожалуйста:

1. Форкните репозиторий
2. Создайте ветку для вашей фичи
3. Добавьте тесты
4. Обновите документацию
5. Отправьте пулреквест

## 📄 Лицензия

MIT License — подробности в файле [LICENSE](LICENSE)

## 🎯 Поддерживаемые приложения

- Alacritty
- Kitty
- i3 / Sway
- Polybar
- Rofi
- Waybar
- Любые другие с поддержкой шаблонов!

## 🔮 Планы развития

- [ ] Поддержка видеофайлов
- [ ] Веб-интерфейс
- [ ] Плагины для редакторов
- [ ] График изменения цветов
- [ ] Экспорт в更多的 форматов (CSS, JSON, XML)

---

**ThemeBuilder** делает процесс темирования вашей системы простым, автоматизированным и эстетически согласованным. Больше не нужно вручную подбирать цвета под обои! 🚀
