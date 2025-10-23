# Rust ASCII Art 🦀

Красивый генератор ASCII-арта слова "RUST" с цветовыми схемами.

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)

## 📦 Установка

### Установка Rust (если не установлен)
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### Установка приложения
```bash
# Клонируйте и установите
git clone <repository-url>
cd rust-ascii
cargo install --path .
```

Убедитесь, что `~/.cargo/bin` в PATH:
```bash
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

## 🚀 Использование

```bash
# Простой запуск
rust-ascii

# Цветовые схемы
rust-ascii -r    # 🔴 Красная
rust-ascii -b    # 🔵 Синяя  
rust-ascii -g    # 🟢 Зелёная
rust-ascii -a    # 🌈 Радужная
rust-ascii -p    # 🟣 Фиолетовая
rust-ascii -o    # 🟠 Оранжевая
rust-ascii -t    # 🔥 Термальная

# Справка
rust-ascii --help
```

## 🎨 Цветовые схемы

- 🔴 **Красная** - мощь и производительность
- 🔵 **Синяя** - надёжность и стабильность  
- 🟢 **Зелёная** - безопасность и эффективность
- 🟣 **Фиолетовая** - инновационность
- 🟠 **Оранжевая** - энергия и скорость
- 🌈 **Радужная** - яркое переливание цветов
- 🔥 **Термальная** - огненный градиент для тёмных терминалов

---

<div align="center">

**Установите и запустите: `rust-ascii`**

`🦀 Собрано с Rust 🦀`

</div>