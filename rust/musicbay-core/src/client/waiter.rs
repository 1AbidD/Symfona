// <copyright file="waiter.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported Waiter.cs to Rust
//
//     This program is free software: you can redistribute it and/or modify
//     it under the terms of the GNU General Public License as published by
//     the Free Software Foundation, version 3.
//
//     This program is distributed in the hope that it will be useful,
//     but WITHOUT ANY WARRANTY; without even the implied warranty of
//     MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//     GNU General Public License for more details.
//
//     You should have received a copy of the GNU General Public License
//     along with this program.  If not, see https://www.gnu.org/licenses/.
//
//     This program is distributed with Additional Terms pursuant to Section 7
//     of the GPLv3.  See the LICENSE file in the root directory of this
//     project for the complete terms and conditions.
//
//     SPDX-FileCopyrightText: JP Dillingham
//     SPDX-License-Identifier: GPL-3.0-only
// </copyright>

//! Waits for a message the server or a peer will send, keyed like Soulseek.NET's `WaitKey`.

use super::ClientError;
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::Duration;
use tokio::sync::oneshot;

/// What a wait ends with: the message, or the error `throw` gave it.
type Reply = oneshot::Sender<Result<Vec<u8>, ClientError>>;

/// Waits first in, first out per key; a wait that times out is skipped when its message arrives.
#[derive(Default)]
pub struct Waiter {
    waits: Mutex<HashMap<String, VecDeque<Reply>>>,
}

impl Waiter {
    /// Registers a wait now, so a reply that arrives before the caller awaits is not lost.
    pub fn wait(
        &self,
        key: &str,
        timeout_ms: u64,
    ) -> impl Future<Output = Result<Vec<u8>, ClientError>> + use<> {
        let (tx, rx) = oneshot::channel();
        if let Ok(mut waits) = self.waits.lock() {
            waits.entry(key.to_owned()).or_default().push_back(tx);
        }
        async move {
            match tokio::time::timeout(Duration::from_millis(timeout_ms), rx).await {
                Ok(Ok(result)) => result,
                Ok(Err(_)) => Err(ClientError::cancelled("The wait was cancelled")),
                Err(_) => Err(ClientError::timeout(format!(
                    "The wait timed out after {timeout_ms} milliseconds"
                ))),
            }
        }
    }

    /// `WaitIndefinitely`: no timeout; ends only by its message or a `throw`.
    pub fn wait_indefinitely(
        &self,
        key: &str,
    ) -> impl Future<Output = Result<Vec<u8>, ClientError>> + use<> {
        let (tx, rx) = oneshot::channel();
        if let Ok(mut waits) = self.waits.lock() {
            waits.entry(key.to_owned()).or_default().push_back(tx);
        }
        async move {
            rx.await
                .unwrap_or_else(|_| Err(ClientError::cancelled("The wait was cancelled")))
        }
    }

    /// Hands `bytes` to the oldest wait on `key` that is still waiting.
    pub fn complete(&self, key: &str, bytes: Vec<u8>) {
        self.finish(key, Ok(bytes));
    }

    /// `Waiter.Throw`: fails the oldest wait on `key` with `error`.
    pub fn throw(&self, key: &str, error: ClientError) {
        self.finish(key, Err(error));
    }

    fn finish(&self, key: &str, result: Result<Vec<u8>, ClientError>) {
        let Ok(mut waits) = self.waits.lock() else {
            return;
        };
        let Some(queue) = waits.get_mut(key) else {
            return;
        };
        let mut result = Some(result);
        while let Some(tx) = queue.pop_front() {
            let Some(r) = result.take() else { break };
            match tx.send(r) {
                Ok(()) => break,
                Err(returned) => result = Some(returned),
            }
        }
        if queue.is_empty() {
            waits.remove(key);
        }
    }
}
