use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Error, ErrorKind, Write, stdin, stdout};
use std::net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::thread::Builder;

use log::{
    warn,
    error
};

const QUEUE_SIZE: usize = 1024;

/// The transport defines how data is sent and received from the client.
/// 
/// The langauge server protocol commonly uses stdio and ipc, but
/// tcp and custom transports are also supported.
/// All errors that occur during sending and receiving will cause the
/// [Server::serve](crate::Server::serve) method to immediately return with an error variant.
/// 
/// Messages are read on a separate thread, which is started by [Server::serve](crate::Server::serve).
/// All callbacks still run on the thread that called it.
pub struct Transport {
    reader: Option<Reader>,
    output: Box<dyn Write>,
    messages: Receiver<Result<Vec<u8>, Error>>,
    pending: VecDeque<Result<Vec<u8>, Error>>,
    error: Option<Error>
}

struct Reader {
    input: Box<dyn BufRead + Send>,
    sender: SyncSender<Result<Vec<u8>, Error>>
}

struct TcpOutput(TcpStream);

impl Write for TcpOutput {
    fn write(&mut self, buffer: &[u8]) -> Result<usize, Error> {
        self.0.write(buffer)
    }

    fn flush(&mut self) -> Result<(), Error> {
        self.0.flush()
    }
}

// The reader thread owns a second handle, which would otherwise keep the connection open
impl Drop for TcpOutput {
    fn drop(&mut self) {
        self.0.shutdown(Shutdown::Both).ok();
    }
}

impl Transport {

    /// Creates a new transport from the given input and output streams.
    /// 
    /// # Arguments
    /// * `input` - The input stream to read from. It is moved to a separate thread.
    /// * `output` - The output stream to write to.
    pub fn custom(input: impl BufRead + Send + 'static, output: impl Write + 'static) -> Transport {
        let (sender, messages) = sync_channel(QUEUE_SIZE);

        Transport {
            reader: Some(Reader {
                input: Box::new(input),
                sender
            }),
            output: Box::new(output),
            messages,
            pending: VecDeque::new(),
            error: None
        }
    }

    /// Opens a tcp connection to the given address and returns a transport.
    /// 
    /// # Argument
    /// * `addr` - The address to connect to.
    pub fn tcp<T: ToSocketAddrs>(addr: T) -> Result<Transport, Error> {
        let listener = TcpListener::bind(addr)?;
        let (output, ..) = listener.accept()?;
        let input = output.try_clone()?;

        Ok(Transport::custom(BufReader::new(input), TcpOutput(output)))
    }

    /// Uses the standard input and output streams and returns a transport.
    /// The output stream is locked as long as the transport exists.
    pub fn stdio() -> Transport {
        Transport::custom(BufReader::new(stdin()), stdout().lock())
    }

    pub(crate) fn error(&mut self) -> &mut Option<Error> {
        &mut self.error
    }

    pub(crate) fn start(&mut self) {
        let Some(reader) = self.reader.take() else { return };
        let thread = Builder::new()
            .name("sync-lsp reader".to_string())
            .spawn(move || reader.run());

        if let Err(error) = thread {
            self.error = Some(error);
        }
    }

    pub(crate) fn send(&mut self, message: String) {
        if self.error.is_some() { return }
        self.error = self.try_send(message).err();
    }

    fn try_send(&mut self, message: String) -> Result<(), Error> {
        write!(self.output, "Content-Length: {}\r\n", message.len())?;
        write!(self.output, "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\n")?;
        write!(self.output, "\r\n{message}")?;
        self.output.flush()
    }

    pub(crate) fn recv(&mut self) -> Option<Vec<u8>> {
        if self.error.is_some() { return None }

        let message = self.pending.pop_front()
            .or_else(|| self.messages.recv().ok())
            .unwrap_or_else(|| Err(ErrorKind::UnexpectedEof.into()));

        match message {
            Ok(message) => Some(message),
            Err(error) => {
                self.error = Some(error);
                None
            }
        }
    }

    pub(crate) fn waiting(&mut self) -> bool {
        if self.pending.is_empty() { self.peek(); }
        self.error.is_some() || !self.pending.is_empty()
    }

    /// Returns the next message that hasn't been peeked yet, without waiting for it.
    /// It will still be returned by [`Transport::recv`] later on.
    pub(crate) fn peek(&mut self) -> Option<&[u8]> {
        if self.pending.len() >= QUEUE_SIZE { return None }

        self.pending.push_back(self.messages.try_recv().ok()?);
        self.pending.back()?.as_deref().ok()
    }
}

impl Reader {
    fn run(mut self) {
        loop {
            let message = self.read();
            let failed = message.is_err();
            if self.sender.send(message).is_err() || failed { break }
        }
    }

    fn read(&mut self) -> Result<Vec<u8>, Error> {
        loop {
            let mut content_length: Option<usize> = None;
            let mut complete = false;
    
            for line in self.input.as_mut().lines() {

                let line = line?;
                if line.is_empty() {
                    complete = true;
                    break
                }

                match line.split_once(": ") {
                    Some(("Content-Length", value)) => content_length = Some(
                        if let Ok(content_length) = value.parse() {
                            content_length
                        } else {
                            error!("Failed to parse Content-Length");
                            continue
                        }
                    ),
                    Some(("Content-Type", value)) => {
                        if !matches!(value, "application/vscode-jsonrpc; charset=utf-8" | "application/vscode-jsonrpc; charset=utf8") {
                            error!("Invalid Content-Type: {value}");
                            continue
                        }
                    },
                    None => warn!("Invalid header: {line}"),
                    Some((header, ..)) => warn!("Unknown header: {header}")
                }
            }

            if !complete { return Err(ErrorKind::UnexpectedEof.into()) }

            let Some(content_length) = content_length else {
                error!("Received a message without a Content-Length");
                continue
            };

            let mut buffer = vec![0; content_length];
            self.input.read_exact(&mut buffer)?;
            return Ok(buffer)
        }
    }
}
