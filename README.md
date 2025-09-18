# WASAPI Loopback Audio Capture

A Rust application that captures system audio using Windows WASAPI (Windows Audio Session API) in loopback mode and logs the audio data to the terminal.

## Features

- **Loopback Audio Capture**: Captures all system audio output (what you hear through speakers/headphones)
- **Real-time Processing**: Runs in a tight loop with minimal latency
- **Audio Analysis**: Displays volume levels, peak detection, and sample statistics
- **Device Information**: Shows audio device details and format information

## Requirements

- Windows operating system
- Rust toolchain (latest stable)

## Building and Running

1. **Build the project:**
   ```bash
   cargo build --release
   ```

2. **Run the application:**
   ```bash
   cargo run
   ```

3. **Stop the application:**
   Press `Ctrl+C` to stop audio capture.

## Output Information

The application displays:

- **Device Information**: Name and audio format details
- **Audio Format**: Sample rate, channels, bit depth, block alignment
- **Real-time Statistics**: 
  - Frame count
  - Number of samples per frame
  - Average volume percentage
  - Peak amplitude
  - Total samples captured

## Example Output

```
Initializing WASAPI loopback audio capture...
Capturing audio from device: Speakers (Realtek High Definition Audio)
Audio format:
  Sample Rate: 44100 Hz
  Channels: 2
  Bits per Sample: 16
  Block Align: 4
Audio capture started. Press Ctrl+C to stop.

Frame 10: 441 samples, Avg Volume: 12.34%, Peak: 4567, Total Samples: 4410
Frame 20: 441 samples, Avg Volume: 8.92%, Peak: 3210, Total Samples: 8820
Frame 30: 441 samples, Avg Volume: 15.67%, Peak: 5432, Total Samples: 13230
...
```

## Technical Details

- Uses **WASAPI loopback mode** to capture system audio output
- **Tight loop** with 1ms sleep to maintain low latency while preventing 100% CPU usage
- Processes audio in **10ms buffer chunks** (configurable)
- Supports various audio formats (primarily optimized for 16-bit PCM)
- **Thread-safe** COM initialization for Windows API integration

## Notes

- The application captures **all system audio output**, including music, videos, games, and system sounds
- Requires Windows Vista or later (WASAPI availability)
- May require elevated privileges depending on system configuration
- Audio data is processed in real-time but not saved to disk (console logging only)

## Troubleshooting

- **No audio detected**: Ensure system audio is playing and volume is not muted
- **Permission errors**: Try running as administrator
- **Build errors**: Ensure you're using a recent Rust toolchain on Windows
