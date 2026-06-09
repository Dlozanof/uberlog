# Uberlog

An opinionated log viewer. If you want to jump straight in just install it, run:

```
uberlog --in-file $whatever_file_you_want_to_read
# Or just pipe some command into it
tail -f $file | uberlog
```

and start filtering/highlighting away:

* `:fh yellow "string"`
* `:fi "other string"`

Push `F` to see the filter list and `d`elete them if you want.

# Installation

You can just download the latest release [binary](https://github.com/Dlozanof/uberlog/releases), please note that only linux is supported, I just added windows and mac because it was easy enough; but I have no means to test them.

Otherwise, assuming you have [Rust](https://www.rust-lang.org/tools/install) in your computer you can just:

```
cargo install --path .
```

And have your binary available in `$HOME/.cargo/bin/uberlog`. From this point you can do whatever you want to make the app available (typically adding `$HOME/.cargo/bin` to your `$PATH`).

# Documentation

## Concepts

**Log source**: Anything that can output text lines, most likely logs. This includes files (behaves like `tail -f`), serial ports or even RTT.

**Commands**: `uberlog` uses vim-like behavior, use colon to start writing a command.

## Main use cases

### Better `less`

```
cat $file | uberlog
# Or
uberlog -i $file
```

### Layer on top of `tail -f`

```
tail -f $file | uberlog
# Or (yes, tail -f behavior is default)
uberlog -i $file
```

### Follow several sources at the same time

This of course differentiates between the sources

```
# Launch some program that outputs logs
$ docker logs -f my_container > my_container_logs
$ cargo run my_backend > backend_logs

# Connect a device to a serial port (/dev/ttyACM0 in this example)

# Open uberlog
$ uberlog

# Inside `uberlog` run
:in_file my_container_logs
:in_file backend_logs
:in_uart /dev/ttyACM0 115200 8N1

# The merged stream can be also streamed out
:out_file merged_logs
```

Or faster with

```
uberlog --in-file my_container_logs --in-file backend_logs --in-uart /dev/ttyACM0,115200,8N1 --out-file merged_logs
```

## Views


### General view

![General View](./docs/pictures/general_view.png)

Most commands can be issued from here, they are vim-like in that they start with `:` and are shown in the bottom line. Available commands in the general view are:

- `:fi <keyword>` : filter out all logs that do not include `<keyword>`
- `:fe <keyword>` : filter out all logs that include `<keyword>`
- `:fh <color> <keyword>` : highlight in `<color>` all logs which contain `<keyword>`. Available colors are: `red`, `green`, `yellow`, `white`, `blue`, `magenta`.
- `:in_file <path>` : start streaming data from the file defined by `path`.
- `:in_uart <port> <baudrate> <settings>` : start streaming data from a UART port.
- `:out_file <path>` : stream the logs to `path`

Keybindings:
- `g` : go to top of logs
- `G` : go to bottom of file
- `/` : search for a keyword (vim style)
- `C` : clear screen
- `q` : quit
- `s` : show source id
- `t` : show timestamp
- `n` / `N` : go to next/previous instance of the keyword last searched for with `/`

Navigation:
- `F` -> Go to `F`ilter view
- Arrow keys / PageUp / PageDown work as one would expect

### Filter view

![Filter View](./docs/pictures/filter_view.png)

This view has two main purposes. The first one is that it gives the user an overview of the existing filters, every entry showing:

- Kind of the filter
- Keyword attached to the filter.  Notice that in case of highlight filters, the information is displayed in the color associated to it. 

The second one is that the user can navigate the filter list with the arrow keys and `d`elete the selected filter (the one with bold text).

## Aliases

A configuration file in `~/.config/uberlog` lets the user define shortcuts for commonly used operations. The configuration file is automatically created if it does not exist. Currently only user-defined aliases are available to configure:

```yaml
# file: ~/.config/uberlog/config.yaml

# Example configuration
aliases:
  # Example alias to apply yellow highlight with only `fy` instead of `fh yellow`
  ":fy": ":fh yellow"
```

## Sources

Many sources can be defined, and `uberlog` can define a single output source as well. The output source does not apply any filters to avoid data loss.

### Standard input 

- Parameters required: none
- Command: not available 
- Direct usage:

```
# Via pipes
tail -f $file | uberlog
cat $file | uberlog
```

### Files

- Parameters required: `path`
- Command: `:in_file <path>`
- Direct usage:

```
# Flag can be set several times to define multiple sources
uberlog --in-file <path> --in-file <path2>
```

### UART

- Parameters required: `port`, `baudrate`, `settings`.
- Command: `:in_uart /dev/ttyACM0 115200 8N1`
- Direct usage:

```
# Normal usage with flags
uberlog --in-uart /dev/ttyACM0,115200,8N1
```

## Sinks

### File

- Parameters required: `path`
- Command: `:out_file <path>`
- Direct usage:

```
# Normal usage with flags
uberlog --out-file <path>
```

> Note: The only supported sink.


## Filters

- `:fi <keyword>` : filter out all logs that do not include `<keyword>`
- `:fe <keyword>` : filter out all logs that include `<keyword>`
- `:fh <color> <keyword>` : highlight in `<color>` all logs which contain `<keyword>`. Available colors are: `red`, `green`, `yellow`, `white`, `blue`, `magenta`.

> Note: It is possible to have multi-word keywords like "hello world" with the quote usage, as well as escaping them
