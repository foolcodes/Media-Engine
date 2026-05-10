# Media Engine

A low-level real-time media streaming engine written in Rust.

`Media-Engine` is an experimental multimedia pipeline focused on UDP-based media transport, packetization, jitter buffering, decoding/rendering, feedback handling, and camera capture. The project is structured as a modular media engine that explores the core building blocks required for real-time video/audio communication systems similar to WebRTC-style pipelines.

Built with Rust, FFmpeg, and UDP sockets, the project demonstrates how media frames move through a complete transport and rendering lifecycle:

* Capture media from camera devices
* Encode/decode media streams
* Packetize media into transport packets
* Send media over UDP
* Handle depacketization and jitter buffering
* Collect playback/network feedback
* Render decoded frames
* Track runtime statistics

---

# Features

* Real-time media transport over UDP
* Packetizer and depacketizer pipeline
* Jitter buffer implementation
* Camera input support using Nokhwa
* FFmpeg-based decoding/rendering
* Runtime statistics and monitoring
* Modular architecture for experimentation
* Feedback and controller system
* Rust-first performance-oriented design

---

# Project Structure

```txt
src/
├── camera.rs           # Camera capture abstraction
├── clock.rs            # Timing and synchronization utilities
├── controller.rs       # Engine orchestration/control logic
├── decode_render.rs    # Decoding and frame rendering pipeline
├── depacketizer.rs     # Reassembles packets into media frames
├── feedback.rs         # Runtime/network feedback handling
├── jitter_buffer.rs    # Handles packet delay and ordering
├── packet.rs           # Packet structures and utilities
├── packetizer.rs       # Splits media frames into transport packets
├── stats.rs            # Runtime statistics collection
├── udp_receiver.rs     # UDP receiving implementation
├── udp_sender.rs       # UDP sending implementation
├── lib.rs              # Library exports
└── main.rs             # Entry point
```

---

# Tech Stack

| Technology             | Purpose                       |
| ---------------------- | ----------------------------- |
| Rust                   | Systems programming language  |
| FFmpeg (`ffmpeg-next`) | Media decoding/rendering      |
| Nokhwa                 | Camera access and capture     |
| socket2                | Low-level UDP socket handling |
| anyhow                 | Error handling                |

---

# Architecture Overview

```txt
Camera Input
      │
      ▼
 Packetizer
      │
      ▼
 UDP Sender ─────────────► UDP Receiver
                                │
                                ▼
                         Jitter Buffer
                                │
                                ▼
                         Depacketizer
                                │
                                ▼
                        Decode & Render
                                │
                                ▼
                           Feedback
```

The engine is designed around modular pipeline stages where each component has a dedicated responsibility. This architecture makes the project easier to extend, debug, and experiment with.

---

# Getting Started

## Prerequisites

Before running the project, ensure you have:

* Rust installed
* Cargo installed
* FFmpeg installed on your system
* A working camera device

### Install Rust

Visit:

```bash
https://rustup.rs
```

### Install FFmpeg

#### macOS

```bash
brew install ffmpeg
```

#### Ubuntu/Debian

```bash
sudo apt update
sudo apt install ffmpeg
```

#### Windows

Install FFmpeg and add it to your PATH.

---

# Installation

Clone the repository:

```bash
git clone https://github.com/foolcodes/Media-Engine.git
cd Media-Engine
```

Build the project:

```bash
cargo build
```

Run the project:

```bash
cargo run
```

---

# Core Modules

## Packetizer

Responsible for splitting raw media frames into smaller UDP-friendly packets.

Key responsibilities:

* Frame fragmentation
* Packet metadata generation
* Sequence management
* Transmission preparation

---

## Depacketizer

Reconstructs original media frames from incoming packets.

Key responsibilities:

* Packet reordering
* Frame reconstruction
* Missing packet handling
* Stream continuity

---

## Jitter Buffer

Buffers incoming packets to smooth out network jitter and packet arrival inconsistencies.

Key responsibilities:

* Delay compensation
* Packet ordering
* Playback stabilization
* Frame timing alignment

---

## Decode & Render

Uses FFmpeg to decode media frames and render them.

Key responsibilities:

* Media decoding
* Frame conversion
* Rendering pipeline
* Playback synchronization

---

## UDP Transport

The transport layer handles packet transmission between peers.

### Sender

* Packet transmission
* Socket management
* Transmission scheduling

### Receiver

* Packet reception
* Network input handling
* Packet forwarding

---

## Feedback System

Tracks runtime conditions and provides feedback to improve streaming stability.

Possible future improvements:

* Adaptive bitrate control
* Packet loss recovery
* Congestion control
* RTT estimation

---

# Why This Project?

`Media-Engine` is a great learning project for understanding:

* Real-time media systems
* UDP networking
* Streaming pipelines
* Low-level multimedia programming
* Video transport architectures
* Jitter buffering strategies
* Media synchronization
* Systems programming in Rust

It serves as a foundational step toward building:

* Video conferencing systems
* Live streaming infrastructure
* WebRTC-like engines
* Multiplayer streaming systems
* Custom media servers

---
