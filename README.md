# listen

minimal audio transcription tool

100% on-premise audio transcription using OpenAI Whisper. No API keys, no cloud services, no data leaves your device.

## features

- record from microphone and transcribe in real-time
- transcribe audio files (mp3, wav, m4a, flac, ogg, etc.)
- multiple language support
- multiple stopping modes: manual (SPACE), auto (VAD), signal (SIGUSR1)
- scripting support with JSON output and quiet mode
- persistent configuration
- works on macOS, Linux, Android (Termux)

## install

### homebrew (mac/linux)
```sh
brew tap gmoqa/listen
brew install listen
```

### termux (android)
```sh
# via package manager (coming soon - pending approval)
pkg install listen

# current install method (one-liner)
curl -sSL https://raw.githubusercontent.com/gmoqa/listen/main/install-termux.sh | bash
```

see [TERMUX.md](TERMUX.md) for detailed android setup

### arch linux
```sh
yay -S listen
```

### one-liner (generic linux/mac)
```sh
curl -sSL https://raw.githubusercontent.com/gmoqa/listen/main/install.sh | bash
```

## usage

### basic recording
```sh
listen              # record and transcribe (english)
listen -l es        # spanish
listen -l fr        # french
listen -m medium    # better model
listen -v           # verbose mode
```

press ENTER (or SPACE) to stop recording (default mode). sending EOF (ctrl-D or closing stdin) also stops recording — useful for scripting.

### stopping modes

**manual stop (default)**
```sh
listen              # press ENTER to stop
```

**auto-stop with silence detection (VAD)**
```sh
listen --vad 4      # stop after 4 seconds of silence (default duration)
listen --vad 2      # stop after 2 seconds of silence
listen --vad 3      # stop after 3 seconds of silence
```

VAD uses RMS energy on 200ms chunks. silence threshold: `0.02`. minimum 1 second of audio before VAD can fire.

**signal control (for scripts/automation)**
```sh
listen --signal-mode &
PID=$!
# do something...
kill -SIGUSR1 $PID  # stop recording
```

### file processing
```sh
listen -f audio.mp3           # transcribe audio file
listen -f audio.wav -l es     # transcribe with language
listen -f audio.m4a -m medium # transcribe with better model
```

supports: mp3, wav, m4a, flac, ogg, and other formats supported by ffmpeg

### scripting / automation
```sh
# output options
listen --quiet                           # no UI, just text
listen --json                            # JSON output
listen -o transcript.txt                 # save to file

# combine flags for automation
listen --quiet --json -o output.json     # silent JSON output
listen --quiet --json --signal-mode      # for background recording
listen --vad 2 --json                    # auto-stop with JSON
```

### MCP stdio server

listen can run as an [MCP](https://modelcontextprotocol.io) stdio server, exposing a `listen_voice` tool for AI assistants (Claude Code, etc.).

```sh
listen --stdio
```

reads JSON-RPC 2.0 from stdin, writes responses to stdout. VAD is used automatically to detect end of speech.

**tool: `listen_voice`**

| parameter | type | default | description |
|-----------|------|---------|-------------|
| model | string | base | whisper model size |
| language | string | es | language code |
| verbose | boolean | false | verbose output |

**configure in Claude Code** (`~/.claude/settings.json` or `.claude/settings.json`):
```json
{
  "mcpServers": {
    "listen": {
      "command": "listen",
      "args": ["--stdio"]
    }
  }
}
```

**example: background recording with signal**
```sh
listen --quiet --json --signal-mode -l es > output.json &
PID=$!
sleep 5  # record for 5 seconds
kill -SIGUSR1 $PID
wait $PID
cat output.json
```

### configuration

**set defaults (persistent)**
```sh
listen config -l es           # set spanish as default language
listen config -m tiny         # set tiny model as default
listen config --vad 3         # enable VAD with 3s silence (persisted; omit to disable)
listen config --signal-mode   # toggle signal mode on/off
listen config --verbose       # toggle verbose mode
listen config --show          # view current config
listen config --reset         # delete config file
```

configuration is saved to `~/.listen/config.json`

**precedence**: CLI args > persisted config > hardcoded defaults (`es`, `base`, VAD off)

```sh
listen config -l es -m tiny  # save defaults
listen                       # uses: es, tiny (from config)
listen -l en                 # uses: en (override), tiny (from config)
```

## models

### philosophy

this project is committed to always using the **best open source language model** available at any given time. when a superior open source model emerges, we will update to it. currently, we use OpenAI Whisper as it represents the state-of-the-art in open source speech recognition.

### available whisper models

models ordered by speed/accuracy tradeoff:

| model | size | speed | accuracy | use case |
|-------|------|-------|----------|----------|
| tiny | ~75MB | fastest | lowest | quick tests, mobile |
| base | ~150MB | fast | good | default, balanced |
| small | ~500MB | medium | better | more accuracy needed |
| medium | ~1.5GB | slow | high | production quality |
| large | ~3GB | slowest | highest | maximum accuracy |

**recommendations:**
- development/testing: `tiny` or `base`
- production: `small` or `medium`
- mobile/termux: `tiny` (avoid medium/large due to memory)

### downloading models

models are **not downloaded automatically**. you must download them manually before first use. models are stored in `~/.cache/whisper/`.

```sh
# create model directory
mkdir -p ~/.cache/whisper

# download a model (replace base with tiny/small/medium/large)
wget https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin \
  -P ~/.cache/whisper/
```

**download all models at once:**
```sh
mkdir -p ~/.cache/whisper
BASE=https://huggingface.co/ggerganov/whisper.cpp/resolve/main

wget $BASE/ggml-tiny.bin   -P ~/.cache/whisper/
wget $BASE/ggml-base.bin   -P ~/.cache/whisper/
wget $BASE/ggml-small.bin  -P ~/.cache/whisper/
wget $BASE/ggml-medium.bin -P ~/.cache/whisper/
wget $BASE/ggml-large.bin  -P ~/.cache/whisper/
```

**verify downloads:**
```sh
ls -lh ~/.cache/whisper/
```

## platform notes

### termux (android)

**microphone permissions**
```sh
# grant storage and microphone permissions
termux-setup-storage
# allow microphone when prompted
```

**recommended models for mobile**
- `tiny` - fastest, lowest memory (~1GB RAM)
- `base` - balanced (default, ~2GB RAM)
- avoid `medium`/`large` on phones (high memory usage)

**troubleshooting**
```sh
# if audio fails, try:
pkg install pulseaudio
pulseaudio --start

# check microphone access
termux-microphone-record -f test.wav -l 1
termux-microphone-record -q
```

## development

### running tests

```sh
cargo test                         # run all tests
cargo test --test cli_integration  # integration tests only
cargo test -- --ignored            # tests requiring whisper model
```

### test structure
- `src/cli.rs` - CLI parsing tests
- `src/config.rs` - configuration and merge logic tests
- `src/audio.rs` - audio processing tests
- `src/transcribe.rs` - transcription tests
- `src/error.rs` - error type tests
- `tests/cli_integration.rs` - end-to-end CLI integration tests

## command reference

### all flags

**modes**
```sh
listen                    # default: record from microphone
listen -f FILE            # transcribe audio file
listen config             # manage configuration
```

**recording options**
```sh
-l, --language LANG       # language code (en, es, fr, de, etc.)
-m, --model MODEL         # whisper model (tiny, base, small, medium, large)
-v, --verbose             # verbose debug output
```

**stopping modes**
```sh
# default: press ENTER or SPACE to stop (EOF also stops)
--vad SECONDS             # auto-stop after N seconds of silence
--signal-mode             # stop with SIGUSR1 signal
```

**output options**
```sh
-q, --quiet               # no UI, only transcription text
-j, --json                # output in JSON format
-o, --output FILE         # write transcription to file
--status-file FILE        # write real-time status to JSON file
--stdio                   # run as MCP stdio server (JSON-RPC)
```

**config subcommand**
```sh
listen config --show      # view current config
listen config --reset     # reset to defaults
listen config -l LANG     # set default language
listen config -m MODEL    # set default model
listen config --vad SEC   # set default VAD duration
listen config --verbose   # toggle verbose
listen config --quiet     # toggle quiet
listen config --json      # toggle JSON output
listen config --signal-mode   # toggle signal mode
listen config --codevoice     # toggle codevoice
listen config --fast-mode     # toggle fast mode
```

### examples

**basic recording**
```sh
listen                             # english, base model
listen -l es                       # spanish
listen -l es -m medium             # spanish with better model
```

**file transcription**
```sh
listen -f audio.mp3                # transcribe file
listen -f audio.mp3 -l es -m small # with options
```

**automation**
```sh
listen --quiet --json              # minimal output
listen --vad 2 --json              # auto-stop with JSON
listen --signal-mode --quiet &     # background recording
```

## uninstall

**homebrew**
```sh
brew uninstall listen
brew untap gmoqa/listen
```

**arch linux**
```sh
yay -R listen
# or
sudo pacman -R listen
```

**termux**
```sh
rm $PREFIX/bin/listen
```

**manual install**
```sh
rm -rf ~/.local/share/listen ~/.local/bin/listen
```

## notes

- all processing happens locally on your device
- no API keys required
- no cloud services or external dependencies
- models must be downloaded manually to `~/.cache/whisper/` before first use (see [downloading models](#downloading-models))
