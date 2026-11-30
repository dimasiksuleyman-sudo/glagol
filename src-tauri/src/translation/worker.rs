use super::{Error, EXECUTABLE};
use std::{fs::File, path::Path, process::Stdio};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    process::{Child, ChildStdin, ChildStdout, Command},
};

pub(super) const MAX_REQUEST: usize = 32 * 1024;
const MAX_REPLY: usize = 256 * 1024;

pub(super) struct Worker {
    child: Child,
    input: ChildStdin,
    output: ChildStdout,
    _verified_files: Vec<File>,
}

impl Worker {
    pub(super) async fn start(root: &Path, files: Vec<File>) -> Result<Self, Error> {
        let mut command = Command::new(root.join(EXECUTABLE));
        command
            .current_dir(root)
            .arg(std::process::id().to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .env_clear()
            .kill_on_drop(true);
        #[cfg(windows)]
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
        let mut child = command.spawn().map_err(|_| Error::Worker)?;
        let input = child.stdin.take().ok_or(Error::Worker)?;
        let output = child.stdout.take().ok_or(Error::Worker)?;
        let mut worker = Self {
            child,
            input,
            output,
            _verified_files: files,
        };
        if !worker
            .read_reply()
            .await
            .map_err(|_| Error::Worker)?
            .is_empty()
        {
            return Err(Error::Worker);
        }
        Ok(worker)
    }

    async fn read_reply(&mut self) -> Result<String, Error> {
        let status = self.output.read_u8().await.map_err(|_| Error::Worker)?;
        let bytes = self.output.read_u32_le().await.map_err(|_| Error::Worker)? as usize;
        if status == 1 && bytes == 0 {
            return Err(Error::Inference);
        }
        if status != 0 || bytes > MAX_REPLY {
            return Err(Error::Worker);
        }
        let mut text = vec![0; bytes];
        self.output
            .read_exact(&mut text)
            .await
            .map_err(|_| Error::Worker)?;
        String::from_utf8(text).map_err(|_| Error::Worker)
    }

    pub(super) async fn translate(&mut self, text: &str) -> Result<String, Error> {
        self.input
            .write_u32_le(text.len() as u32)
            .await
            .map_err(|_| Error::Worker)?;
        self.input
            .write_all(text.as_bytes())
            .await
            .map_err(|_| Error::Worker)?;
        let reply = self.read_reply().await?;
        if reply.trim().is_empty() {
            return Err(Error::Inference);
        }
        Ok(reply)
    }

    pub(super) async fn shutdown(mut self) {
        // Forced shutdown also works when the worker is blocked in native inference.
        let _ = self.child.kill().await;
    }

    #[cfg(test)]
    pub(super) fn id(&self) -> Option<u32> {
        self.child.id()
    }

    #[cfg(test)]
    pub(super) async fn interrupt(&mut self) {
        let _ = self.child.kill().await;
    }
}
