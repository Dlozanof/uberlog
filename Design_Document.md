# Uberlog design

## Concepts

**Log source**: Anything that can output text lines, most likely logs. This includes files (behaves like `tail -f`), serial ports or even RTT.
**Commands**: `uberlog` uses vim-like behavior, use colon to start writing a command.

## Top level usage

The main use cases are:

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
:in_uart /dev/ttyACM0,115200,8N1

# The merged stream can be also streamed out
:out_file merged_logs
```

Or faster with

```
uberlog --file my_container_logs --file backend_logs --uart /dev/ttyACM0,115200,8N1 --out merged_logs
```

## Shortcuts

A configuration file in `~/.config/uberlog` lets the user define shortcuts for commonly used operations.

## Design considerations

### Sources

Many sources can be defined, and `uberlog` can define a single output source as well. The output source does not apply any filters to avoid data loss.

#### Standard input 

When piping data to uberlog a File source is created, as described below.
Parameters required: none
Command: not available 
Direct usage:
```
# Via pipes
tail -f $file | uberlog
cat $file | uberlog
```

#### Files

Parameters required: `path`
Command: `:in_file <path>`
Direct usage:
```
# Flag can be set several times to define multiple sources
uberlog --file <path> --file <path2>
```

#### UART

Parameters required: `port`, `baudrate`, `settings`.
Command: `:in_uart /dev/ttyACM0 115200 8N1`
Direct usage:
```
# Normal usage with flags
uberlog --uart /dev/ttyACM0,115200,8N1

# Will use the last used setting
uberlog --uart
```

### Sinks

#### File

The only supported sink.

Parameters required: `path`
Command: `:out_file <path>`
Direct usage:
```
# Normal usage with flags
uberlog --out <path>
```

### Filters

- `:filter i <keyword>` : filter out all logs that do not include `<keyword>`
- `:filter e <keyword>` : filter out all logs that include `<keyword>`
- `:filter h <color> <keyword>` : highlight in `<color>` all logs which contain `<keyword>`. Available colors are: `red`, `green`, `yellow`, `white`, `blue`, `magenta`.

> Note:
> It is possible to have multi-word keywords like "hello world" with the quote usage, as well as escaping them

# Extension: Embedded


