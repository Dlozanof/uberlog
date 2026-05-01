# Uberlog

An opinionated log viewer. If you want to jump straight in just install it and do:

```
uberlog --file $whatever_file_you_want_to_read
```

And start filtering/highlighting away:

* `:filter highlight yellow "string"`
* `:filter include "other string"`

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
```

### Layer on top of `tail -f`

```
tail -f $file | uberlog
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
uberlog --file my_container_logs --file backend_logs --uart /dev/ttyACM0,115200,8N1 --out merged_logs
```

## Views


### General view

![General View](./docs/pictures/general_view.png)

Most commands can be issued from here, they are vim-like in that they start with `:` and are shown in the bottom line. Available commands in the general view are:

- `:filter i <keyword>` : filter out all logs that do not include `<keyword>`
- `:filter e <keyword>` : filter out all logs that include `<keyword>`
- `:filter h <color> <keyword>` : highlight in `<color>` all logs which contain `<keyword>`. Available colors are: `red`, `green`, `yellow`, `white`, `blue`, `magenta`.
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
- `P` -> Go to Log source view
- Arrow keys / PageUp / PageDown work as one would expect

### Log source view

![Log source view](./docs/pictures/log_source_view.png)

In this view `uberlog` will report the different sources configured. There are no keybindings in this view, it is purely a read only view.

### Filter view

![Filter View](./docs/pictures/filter_view.png)

This view has two main purposes. The first one is that it gives the user an overview of the existing filters, every entry showing:

- Index of the filter
- Kind of the filter
- Keyword attached to the filter.  Notice that in case of highlight filters, the information is displayed in the color associated to it. 

The second one is that the user can navigate the filter list with the arrow keys and `d`elete the selected filter (the one with bold text).

## Aliases

A configuration file in `~/.config/uberlog` lets the user define shortcuts for commonly used operations. The configuration file is automatically created if it does not exist. Currently only user-defined aliases are available to configure:

```yaml
# file: ~/.config/uberlog/config.yaml
alias_list:
- alias: :fy
  expanded: :filter h yellow
- alias: :fr
  expanded: :filter h red
- alias: :fe
  expanded: :filter e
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

> Note: When piping data to uberlog a File source is created, as described below.

### Files

- Parameters required: `path`
- Command: `:in_file <path>`
- Direct usage:

```
# Flag can be set several times to define multiple sources
uberlog --file <path> --file <path2>
```

### UART

- Parameters required: `port`, `baudrate`, `settings`.
- Command: `:in_uart /dev/ttyACM0 115200 8N1`
- Direct usage:

```
# Normal usage with flags
uberlog --uart /dev/ttyACM0,115200,8N1

# Will use the last used setting (TBD: persistence mechanism)
uberlog --uart
```

## Sinks

### File

- Parameters required: `path`
- Command: `:out_file <path>`
- Direct usage:

```
# Normal usage with flags
uberlog --out <path>
```

> Note: The only supported sink.


## Filters

- `:filter i <keyword>` : filter out all logs that do not include `<keyword>`
- `:filter e <keyword>` : filter out all logs that include `<keyword>`
- `:filter h <color> <keyword>` : highlight in `<color>` all logs which contain `<keyword>`. Available colors are: `red`, `green`, `yellow`, `white`, `blue`, `magenta`.

> Note: It is possible to have multi-word keywords like "hello world" with the quote usage, as well as escaping them


# Design

## Components

This application is built on top of `ubercore`, another crate that contains the implementation of the sources/sinks used by this and other applications. This repository focuses only on the UI and specific features of `uberlog`.

The elements `uberlog` uses and are provided by `ubercore` are:

- LogSink trait
- LogSource trait
- Commander struct
- Sinks and sources described in this document

## LogSink trait

When a sink is created, it creates a thread and starts streaming data. The handle is stored in the Commander struct.

The single definition that must be provided is `delete()` which stops the thread cleanly and removes the source.

## LogSource trait

When a source is created, it creates a thread and starts streaming data. The handle is stored in the Commander struct.

The single definition that must be provided is `delete()` which stops the thread cleanly and removes the source.

## Commander struct

Essentially the context for a thread that will execute operations on sinks/sources and notify some other thread that is interested in them.

It works by waiting for some stimuli (including a configurable tick timer, which allows an UI thread to redraw at least at the tick frequency) and sending an event related to it. Most of the time is a log message from a sink, but it can be also errors or commands from another thread; for example adding a new log source.

When a new source is created, Commander stores a pointer to an `impl LogSource`, its thread handle and its ID; plus an extra tx/rx `mpsc<LogMessage>` channel pair to receive logs from it.

> Maybe also some `ErrorSource/Sink`??

## Architecture

`uberlog` provides a TUI running on the main thread, and on initialization a Commander thread/struct is created; then connected to the main thread. From this point the TUI will be completely reactive to the notifications from the Commander, and will send commands to it from user input.

### Filtering

The TUI stores a raw array of log messages, including timestamp and log source information. However there is another array of filtered messages which is what is shown to the user. Every time a new log message arrives it is automatically stored in the raw array, but also into the filtered message array (if passes through the filters).

Removing a filter triggers a full reprocessing of the raw array.

