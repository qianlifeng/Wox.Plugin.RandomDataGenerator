# Wox Random Data Generator

Generate random numbers, UUIDs, passwords, emails, names, phones, colors, dates, IPs, MACs, URLs, booleans, hex strings, lorem text and countries from the Wox launcher. Written in Rust (WASM).

## Usage

Trigger keywords: `random`, `rd`.

```
random                      # catalog with one sample per common format
random number 10 1-100      # 10 integers in range 1..100 (add "float" for decimals)
random uuid 5 nodash        # styles: nodash | braces | urn
random password 3 24 alnum  # count, length, charset (all|alnum|letters|digits)
random name 5 first         # first | last
random ip v6
random date 3 2020-01-01 2024-12-31 datetime   # iso | datetime | unix
random lorem 2 paragraphs
random 5                    # shortcut for "number 5"
```

Commands: number, uuid, password, email, name, phone, color, date, ip, mac, url, bool, hex, lorem, words, sentences, paragraphs, country (with aliases such as `num`, `guid`, `pwd`, `word`, `para`).

Actions: Copy (default), Copy JSON, Copy comma-separated (multiple values), Regenerate.

## Settings

Default count (1-100), number minimum / maximum, password length (4-128), password character set, date format.

## Plugin tool

`generate_random_data` (format, count, min, max, length) is exposed as a static Plugin Tool.

## Build

```
make test      # cargo test
make package   # builds wasm32-wasip1 and packages wox.plugin.randomdatagenerator.wox
```
