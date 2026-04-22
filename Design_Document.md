# Design document 

## Concepts

**Log source**: Anything that can output text lines, most likely logs. This includes files (behaves like `tail -f`), serial ports, or even RTT.

**Commands**: `uberlog` uses vim-like behavior. Use `:` to enter command mode. In it:

* `Enter` executes the command
* `Esc` cancels
* Errors are displayed in the UI (vim-like)

---

## Main use cases

### Better `less`

```bash
cat $file | uberlog
```

---

### Layer on top of `tail -f`

```bash
tail -f $file | uberlog
```

---

### Follow several sources at the same time

This differentiates between sources in the UI.

```bash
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

# The merged stream can also be streamed out
:out_file merged_logs
```

Or faster with:

```bash
uberlog \
  --file my_container_logs \
  --file backend_logs \
  --uart /dev/ttyACM0,115200,8N1 \
  --out merged_logs
```

---

## Shortcuts (aliases)

A configuration file in `~/.config/uberlog/config.yaml` lets the user define command aliases.

Example:

```yaml
alias_list:
- alias: :fy
  expanded: :filter h yellow
- alias: :fr
  expanded: :filter h red
- alias: :fe
  expanded: :filter e
```

Aliases are simple text expansions applied before command parsing.

---

## Sources

Multiple sources can be defined. `uberlog` can also define a single output sink.

> Warning: The output sink does **not** apply filters.

---

### Standard input

* Parameters required: none
* Command: not available

```bash
# Via pipes
tail -f $file | uberlog
cat $file | uberlog
```

> Note: When piping data to `uberlog`, a File source is implicitly created.

---

### Files

* Parameters required: `path`
* Command: `:in_file <path>`

```bash
# Flag can be set several times to define multiple sources
uberlog --file <path> --file <path2>
```

---

### UART

* Parameters required: `port`, `baudrate`, `settings`
* Command: `:in_uart /dev/ttyACM0,115200,8N1`

```bash
# Normal usage with flags
uberlog --uart /dev/ttyACM0,115200,8N1

# Will use the last used setting
uberlog --uart
```

---

## Sinks

### File

* Parameters required: `path`
* Command: `:out_file <path>`

```bash
# Normal usage with flags
uberlog --out <path>
```

> Note: This is the only supported sink.

> Note: Output is always **raw (unfiltered)**.

---

## Filters

* `:filter i <keyword>` → include only logs containing `<keyword>`
* `:filter e <keyword>` → exclude logs containing `<keyword>`
* `:filter h <color> <keyword>` → highlight logs containing `<keyword>`

Available colors:
`red`, `green`, `yellow`, `white`, `blue`, `magenta`

> Multi-word keywords are supported using quotes, with escaping where needed.

---

# Design

## Components

This application is built on top of `ubercore`, another repository that contains the implementation of sources/sinks used by this and other applications. This repository focuses only on the UI and `uberlog`-specific features.

Elements provided by `ubercore`:

* `LogSink` trait
* `LogSource` trait
* `Commander` struct
* Sinks and sources described in this document

---

## LogSink trait

A sink consumes log messages.

When a sink is created, it spawns a thread responsible for handling incoming data. The handle is stored in the `Commander`.

Required method:

* `Delete()` → stops the thread cleanly and removes the sink

---

## LogSource trait

A source produces log messages.

When a source is created, it spawns a thread that continuously streams data. The handle is stored in the `Commander`.

Required method:

* `Delete()` → stops the thread cleanly and removes the source

---

## Commander struct

Acts as the central coordination point.

It:

* Receives messages from sources
* Processes commands from the UI
* Sends events to the UI thread

Communication is done via channels:

```rust
mpsc<CommanderCmd>
mpsc<SourceCmd>
```

Where `CommanderCmd` can represent:

* A log message
* An error event
* A command to execute

And `SourceCmd`:

* A log message
* An error event
* A command, mostly to stop the thread

The Commander waits on:

* Incoming messages from sources
* Commands from the UI
* A configurable tick (used for UI refresh)

---

### Source registration

When a new source is created, the Commander stores:

* A pointer to `impl LogSource`
* Its thread handle
* Its unique ID

Then, it sends an UiCmd for the UI to update 

---

## Architecture

`uberlog` runs a TUI on the main thread.

On initialization:

1. A `Commander` thread is created
2. The TUI connects to it via channels
3. The system becomes fully event-driven

* The TUI reacts to events from the Commander
* User input is sent back as commands

---

## Filtering

The TUI maintains:

* A **raw array** of all log messages
* A **filtered array** used for display

Behavior:

* New messages are always appended to the raw array
* They are also added to the filtered array if they pass active filters
* Removing a filter triggers a full reprocessing of the raw array

This approach prioritizes simplicity over optimization.

---

## Error handling

Errors from sources/sinks are sent through the `Commander` using `CustomEnum`.

They are displayed directly in the UI, following a vim-like feedback model.

---

## Notes / assumptions

* Logging throughput is assumed to be moderate; no special backpressure handling is implemented
* Memory usage is assumed to be acceptable on a standard PC (no hard limits or ring buffers)
* The system favors simplicity and clarity over heavy optimization
