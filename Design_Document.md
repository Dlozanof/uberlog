# Uberlog design

## Concepts

Log source: Anything that can output text lines, most likely logs. This includes files (behaves like `tail -f`), serial ports or even RTT.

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
$ picocom .... > serial_port_logs
# Open uberlog
$ uberlog

# Inside `uberlog` run
:stream_in my_container_logs
:stream_in backend_logs
:stream_in serial_port_logs

# The merged stream can be also streamed out
:stream_out merged_logs
```

### Shortcuts

A configuration file in `~/.config/uberlog` lets the user define shortcuts for commonly used operations


## Design considerations

### Sources

Many sources can be defined, and `uberlog` can define a single output source as well. The output source does not apply any filters to avoid data loss.

#### Files

No particular features

#### UART need to be managed since it requires settings.

For sure a command is added `:stream_uart /dev/ttyACM0 115200 8N1`. And with shorctus: `:acm0`

Option 1: Autodiscovery if no settings provided??

### Filters

- `:filter i <keyword>` : filter out all logs that do not include `<keyword>`
- `:filter e <keyword>` : filter out all logs that include `<keyword>`
- `:filter h <color> <keyword>` : highlight in `<color>` all logs which contain `<keyword>`. Available colors are: `red`, `green`, `yellow`, `white`, `blue`, `magenta`.

> Note:
> It is possible to have multi-word keywords like "hello world" with the quote usage, as well as escaping them

# Extension: Embedded


