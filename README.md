<p align="center">
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" />
  <img src="https://img.shields.io/badge/Solana-9945FF?style=for-the-badge&logo=solana&logoColor=white" />
  <img src="https://img.shields.io/badge/Anchor-0A0A0A?style=for-the-badge&logo=anchor&logoColor=white" />
  <img src="https://img.shields.io/badge/PostgreSQL-316192?style=for-the-badge&logo=postgresql&logoColor=white" />
  <img src="https://img.shields.io/badge/Redis-DC382D?style=for-the-badge&logo=redis&logoColor=white" />
  <img src="https://img.shields.io/badge/Docker-2496ED?style=for-the-badge&logo=docker&logoColor=white" />
  <img src="https://img.shields.io/badge/WebSocket-333333?style=for-the-badge&logo=websocket&logoColor=white" />
  <img src="https://img.shields.io/badge/Postman-FF6C37?style=for-the-badge&logo=postman&logoColor=white" />
</p>

# 🏦 Oracle Integration & Price Feed System  
### A Realistic Multi-Oracle Architecture for Perpetual Futures DEX  
**Author:** Venkata Vamsi Krishna  
**Submission:** GoQuant Assignment  
**Repository:** Private (Confidential, not for public distribution)

---

## 📌 Overview

This project implements the architecture for a **manipulation-resistant, high-availability Oracle Price Feed System** designed for a Perpetual Futures DEX.

It integrates:

- **Pyth Network Price Feeds (Solana)**
- **Switchboard Oracle Aggregators**
- **Solana RPC + Anchor Program**
- **Rust Backend**
- **Redis Caching Layer**
- **PostgreSQL Historical Storage**
- **REST + WebSocket API Server**

This system is the *single source of truth* for mark prices, funding rate calculations, and liquidation triggers.

---

## 🚀 Features

### 🟦 **1. Multi-Oracle Integration**
- Fetches price feeds from **Pyth** and **Switchboard**
- Validates staleness, confidence, and deviation thresholds
- Median-based consensus calculation

### 🟩 **2. On-Chain Anchor Program**
- Validates oracle-submitted price data
- Ensures confidence/staleness thresholds
- Rejects manipulated or outlier prices

### 🟧 **3. Rust Backend Service**
- WebSocket subscriptions to oracle sources
- Price aggregation engine
- Redis-based fast caching
- PostgreSQL history storage
- Real-time WebSocket streaming

### 🟥 **4. High Reliability & Failover**
- Automatic fallback between oracle sources
- Health monitoring and heartbeat validation
- Circuit breaker logic for unhealthy sources

---

## 📁 Project Structure

oracle_price_service_realistic/
├── anchor-program/
│ ├── programs/
│ │ └── oracle_integration/
│ │ ├── Cargo.toml
│ │ └── src/
│ │ ├── lib.rs
│ │ ├── instructions.rs
│ │ └── state.rs
│
├── backend/
│ ├── Cargo.toml
│ └── src/
│ ├── main.rs
│ └── oracle_manager.rs
│
├── docs/
│ ├── architecture.md
│ ├── api.md
│ ├── runbook.md
│ └── video_script.md
│
├── infra/
│ └── docker-compose.yml
│
├── migrations/
│ └── 001_create_tables.sql
│
├── README.md
└── .gitignore
