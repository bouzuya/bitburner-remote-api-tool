/// A `MakeWriter` for `tracing_subscriber::fmt` that sends each log line to a channel.
#[derive(Clone)]
pub struct LogMakeWriter {
    tx: ::tokio::sync::mpsc::UnboundedSender<String>,
}

impl LogMakeWriter {
    pub fn new(tx: ::tokio::sync::mpsc::UnboundedSender<String>) -> Self {
        Self { tx }
    }
}

impl<'a> ::tracing_subscriber::fmt::MakeWriter<'a> for LogMakeWriter {
    type Writer = LogWriter;

    fn make_writer(&'a self) -> Self::Writer {
        LogWriter {
            buf: vec![],
            tx: self.tx.clone(),
        }
    }
}

/// Sends each line written to it to a channel, without the line break.
///
/// A line without a line break at the end is sent when the writer is dropped.
pub struct LogWriter {
    /// Bytes of the line that is not terminated yet.
    buf: Vec<u8>,
    tx: ::tokio::sync::mpsc::UnboundedSender<String>,
}

impl LogWriter {
    fn send(&self, line: &[u8]) {
        match self.tx.send(String::from_utf8_lossy(line).into_owned()) {
            Err(_) => {
                // do nothing (the receiver is gone, and there is nowhere to log it)
            }
            Ok(()) => {
                // do nothing
            }
        }
    }
}

impl std::io::Write for LogWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.buf.extend_from_slice(buf);
        while let Some(index) = self.buf.iter().position(|it| *it == b'\n') {
            let line = self.buf.drain(..=index).collect::<Vec<u8>>();
            self.send(&line[..index]);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Drop for LogWriter {
    fn drop(&mut self) {
        match self.buf.is_empty() {
            false => self.send(&self.buf),
            true => {
                // do nothing
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Receives all lines sent so far.
    fn recv_all(rx: &mut ::tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<String> {
        let mut lines = vec![];
        loop {
            match rx.try_recv() {
                Err(
                    ::tokio::sync::mpsc::error::TryRecvError::Empty
                    | ::tokio::sync::mpsc::error::TryRecvError::Disconnected,
                ) => break,
                Ok(line) => lines.push(line),
            }
        }
        lines
    }

    #[test]
    fn test_log_writer() -> ::anyhow::Result<()> {
        use ::tracing_subscriber::fmt::MakeWriter as _;
        use std::io::Write as _;
        let (tx, mut rx) = ::tokio::sync::mpsc::unbounded_channel();
        let make_writer = LogMakeWriter::new(tx);
        let mut writer = make_writer.make_writer();
        writer.write_all(b"a\nb")?;
        assert_eq!(recv_all(&mut rx), vec!["a".to_string()]);
        writer.write_all(b"c\n\nd\n")?;
        assert_eq!(
            recv_all(&mut rx),
            vec!["bc".to_string(), "".to_string(), "d".to_string()]
        );
        writer.write_all(b"e")?;
        drop(writer);
        assert_eq!(recv_all(&mut rx), vec!["e".to_string()]);
        Ok(())
    }

    #[test]
    fn test_log_writer_with_subscriber() {
        let (tx, mut rx) = ::tokio::sync::mpsc::unbounded_channel();
        let subscriber = ::tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(LogMakeWriter::new(tx))
            .finish();
        ::tracing::subscriber::with_default(subscriber, || {
            ::tracing::info!("message 1");
            ::tracing::warn!("message 2");
        });
        let lines = recv_all(&mut rx);
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines[0].contains("INFO"), "{lines:?}");
        assert!(lines[0].ends_with("message 1"), "{lines:?}");
        assert!(lines[1].contains("WARN"), "{lines:?}");
        assert!(lines[1].ends_with("message 2"), "{lines:?}");
    }
}
