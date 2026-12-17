use anyhow::{Context, anyhow};
use ssh2::{Session, Sftp};
use std::{
    borrow::Cow,
    fs::File,
    io::BufReader,
    net::TcpStream,
    path::{Path, PathBuf},
};
use url::Url;

use crate::config::Config;

pub struct SFTPModule {
    file_path: Box<Path>,
    remote_path: String,
    compression_enabled: bool,
    upload_buffer_size: usize,
    session: Session,
    sftp_session: Option<Sftp>,
}

pub struct SFTPModuleBuilder {
    remote_url: Url,
    file_path: Box<Path>,
    host: Option<String>,
    port: Option<u16>,
    remote_path: String,
    compression_enabled: bool,
    upload_buffer_size: Option<usize>,
    upload_buffer_size_raw: String,
    username: Option<String>,
    session: Option<Session>,
    sftp_session: Option<Sftp>,
}

impl SFTPModuleBuilder {
    pub fn new(file_path: &Path, config: &Config) -> SFTPModuleBuilder {
        let remote_url: Url = Url::parse(&config.remote).expect("NO PARSE!"); //.context("Could not parse remote URL!")?;
        let remote_path: &str = remote_url.path();
        let compression_enabled: bool = config
            .sftp
            .as_ref()
            .and_then(|sftp| sftp.compression_enabled)
            .unwrap_or(true);
        let upload_buffer_size_raw = config
            .sftp
            .as_ref()
            .and_then(|sftp| sftp.file_buffer_size.as_deref())
            .unwrap_or("128 MiB");

        // let session: Session =
        //     SFTPModuleBuilder::setup_ssh_session(host, port, compression_enabled).expect("WHA!");
        // let sftp_session: Sftp = session
        //     .sftp()
        //     .context("Could not create SFTP session! Make sure the remote server supports SFTP.")?;
        SFTPModuleBuilder {
            host: None,
            port: None,
            username: None,
            session: None,
            file_path: file_path.into(),
            remote_path: remote_path.to_string(),
            compression_enabled: compression_enabled,
            upload_buffer_size: None,
            upload_buffer_size_raw: upload_buffer_size_raw.to_string(),
            sftp_session: None,
            remote_url,
        }
    }

    pub fn host(&mut self) -> anyhow::Result<&SFTPModuleBuilder> {
        self.host = Some(
            self.remote_url
                .host_str()
                .expect("Could not retrieve remote host from URL!")
                .to_string(),
        );
        Ok(self)
    }

    pub fn port(mut self) -> anyhow::Result<SFTPModuleBuilder> {
        let remote_url: Url = Url::parse(&self.config.remote).expect("NO PARSE!"); //.context("Could not parse remote URL!")?;
        let port: u16 = remote_url.port().unwrap_or(22);
        self.port = Some(port);
        Ok(self)
    }

    pub fn username(mut self) -> anyhow::Result<SFTPModuleBuilder> {
        let remote_url: Url = Url::parse(&self.config.remote).expect("NO PARSE!"); //.context("Could not parse remote URL!")?;
        let mut username: String = remote_url.username().to_string();
        if username.is_empty() {
            username = whoami::username()
                .context("No username specified and could not retrieve system username!")?;
        }
        self.username = Some(username);
        Ok(self)
    }

    pub fn upload_buffer_size(mut self) -> anyhow::Result<SFTPModuleBuilder> {
        let upload_buffer_size = usize::try_from(
            size::Size::from_str(&self.upload_buffer_size_raw)
                .expect("NOT PARSE BUFFER")
                //.context("Could not parse buffer size!")?
                .bytes(),
        )
        .unwrap_or_else(|err| {
            log::error!(
                "Error parsing SFTP file buffer size! Using default of 128 MiB...\nError: {err}"
            );
            128 * 1024 * 1024
        });
        self.upload_buffer_size = Some(upload_buffer_size);
        Ok(self)
    }

    pub fn session(mut self) -> anyhow::Result<SFTPModuleBuilder> {
        let session: Session = self.setup_ssh_session()?;
        self.session = Some(session);
        Ok(self)
    }

    pub fn sftp_session(mut self) -> anyhow::Result<SFTPModuleBuilder> {
        let sftp_session: Sftp = self
            .session
            .clone()
            .expect("SSH Session needs to be established before establishing SFTP session!")
            .sftp()
            .context("Could not create SFTP session! Make sure the remote server supports SFTP.")?;
        self.sftp_session = Some(sftp_session);
        Ok(self)
    }

    // pub fn setup(mut self) -> anyhow::Result<SFTPModuleBuilder> {
    //     self.host();
    //     self.port();
    //     self.username;
    //     self.upload_buffer_size();
    //     self.session();
    //     self.sftp_session();
    //     Ok(self)
    // }

    pub fn build(self) -> SFTPModule {
        SFTPModule {
            file_path: self.file_path,
            remote_path: self.remote_path,
            compression_enabled: self.compression_enabled,
            upload_buffer_size: self.upload_buffer_size,
            session: self.session,
            sftp_session: self.sftp_session,
        }
    }

    fn authenticate_ssh_keys(
        username: &str,
        public_key_path: &str,
        private_key_path: &str,
        private_key_password: Option<&str>,
        session: &Session,
    ) -> anyhow::Result<()> {
        let pub_path = PathBuf::from(shellexpand::tilde(public_key_path).as_ref());
        let priv_path = PathBuf::from(shellexpand::tilde(private_key_path).as_ref());

        log::info!("Trying SFTP private key authentication...");

        session.userauth_pubkey_file(
            username,
            Some(&pub_path),
            &priv_path,
            private_key_password,
        )?;

        log::debug!("SFTP private key authentication succeded");

        Ok(())
    }

    fn authenticate_ssh_password(&self, password: &str) -> anyhow::Result<()> {
        log::info!("Trying SFTP password authentication...");

        self.session.userauth_password(&self.username, password)?;

        log::debug!("SFTP password authentication succeded");

        Ok(())
    }

    /// Authenticates the SSH session
    ///
    /// # Arguments
    /// * `username`    - Username to log in with
    /// * `session`     - SSH session
    /// * `config`      - Parsed configuration file
    pub fn authenticate_ssh(&mut self, config: &Config) -> anyhow::Result<()> {
        let Some(sftp_cfg) = config.sftp.as_ref() else {
            return Err(anyhow!("No SFTP configuration provided!"));
        };

        // Try public key auth
        if let Some(pub_path) = &sftp_cfg.public_key_path
            && let Some(priv_path) = &sftp_cfg.private_key_path
        {
            let mut priv_pwd = sftp_cfg.private_key_password.as_deref();
            if priv_pwd == Some("") {
                priv_pwd = None;
            }
            if let Err(err) = SFTPModuleBuilder::authenticate_ssh_keys(
                &self.username,
                pub_path,
                priv_path,
                priv_pwd,
                &self.session,
            ) {
                log::error!(
                    "SFTP public key authentication failed: {err}\nFalling back to password authentication..."
                );
            } else {
                return Ok(());
            }
        } else if sftp_cfg.public_key_path.is_some() && sftp_cfg.private_key_path.is_none() {
            log::error!("SFTP public key configured, but private key is missing!");
        } else if sftp_cfg.public_key_path.is_none() && sftp_cfg.private_key_path.is_some() {
            log::error!("SFTP private key configured, but public key is missing!");
        }

        // Try password auth
        if let Some(password) = sftp_cfg.password.as_deref()
            && !password.is_empty()
        {
            if let Err(err) = self.authenticate_ssh_password(password) {
                log::error!("SFTP password authentication failed: {err}");
            } else {
                return Ok(());
            }
        } else {
            log::error!("No password set for SFTP password authentication!");
            return Err(anyhow!("Failed to authenticate SFTP"));
        }

        // No authentication methods worked
        Err(anyhow!("Failed to authenticate SFTP"))
    }

    /// Creates SSH session
    ///
    /// # Arguments
    /// * `host`                    - Remote host IP/domain
    /// * `port`                    - Port to connect to
    /// * `compression_enabled`     - If connection compression should be enabled
    fn setup_ssh_session(&self) -> anyhow::Result<Session> {
        // Connect to SSH
        let host = self
            .host
            .as_ref()
            .expect("Host has the be set earlier by calling the `host()` function!");
        let port = self
            .port
            .expect("Port has to be set earlier by calling the `port()` function!");
        let compression_enabled = self.compression_enabled;
        let tcp: TcpStream = TcpStream::connect(format!("{host}:{port}"))
            .context("Could not connect to SSH server!")?;
        let mut session: Session = Session::new().context("Could not create SSH session!")?;
        session.set_compress(compression_enabled);
        session.set_tcp_stream(tcp);
        session
            .handshake()
            .context("Could not handshake SSH server!")?;
        Ok(session)
    }
}

impl Drop for SFTPModule {
    fn drop(&mut self) {
        self.session
            .channel_session()
            .expect("A")
            .close()
            .expect("D");
        self.session
            .channel_session()
            .expect("A")
            .wait_close()
            .expect("S");
    }
}

impl SFTPModule {
    /// Deletes oldest backups on SFTP remote, and keeps N newest
    ///
    /// # Arguments
    /// * `n`                   - Amount of backups to keep
    /// * `backup_name_stem`    - Stem of the backup name, used to identify the backups on remote
    /// * `remote_path`         - Path on remote to the directory containing backups
    /// * `sftp_session`        - Established SFTP session
    pub fn delete_old_backups(
        n: u16,
        backup_name_stem: &str,
        remote_path: &str,
        sftp_session: &Sftp,
    ) -> anyhow::Result<()> {
        let mut dir_content = sftp_session
            .readdir(remote_path)
            .context("Could not read remote backup directory content!")?;
        dir_content.sort_by_key(|x| x.0.file_name().unwrap_or_default().to_os_string());

        let mut skip_counter = n;
        for x in &dir_content {
            let file_name =
                x.0.file_name()
                    .ok_or_else(|| anyhow!("Could not retrieve remote file name for deletion!"))?
                    .to_string_lossy();

            if !x.1.is_file() || !file_name.contains(backup_name_stem) {
                continue;
            }
            if skip_counter > 0 {
                skip_counter -= 1;
                continue;
            }

            log::debug!("Deleting old backup: {x:?}");
            sftp_session
                .unlink(&x.0)
                .context("Could not delete old backup: {x:?}")?;
        }

        Ok(())
    }

    /// Uploads the backup, to be called by `upload_sftp` above
    ///
    /// # Arguments
    /// * `remote_path`         - Path to the backup directory on remote server
    /// * `backup_name`         - File name of the backup to upload
    /// * `file_path`           - Path to the file to upload on local system
    /// * `buffer_size_bytes`   - Size in bytes for the file read buffer
    /// * `sftp_session`        - Established SFTP session
    pub fn upload_backup(self, backup_name: &str) -> anyhow::Result<()> {
        // read file
        let file: File = File::open(&self.file_path).context("Failed to open file to upload!")?;
        let mut buf_reader: BufReader<File> =
            BufReader::with_capacity(self.upload_buffer_size, file);

        // Write file to remote
        let remote_file_path: PathBuf = Path::join(Path::new(&self.remote_path), backup_name);
        log::debug!("Uploading to {}", remote_file_path.display());
        let mut remote_file = &self
            .sftp_session
            .expect("SFTP session needs to be established before download!")
            .create(&remote_file_path)
            .context("Could not create file on remote!")?;
        std::io::copy(&mut buf_reader, &mut remote_file)
            .context("Could not write file to remote!")?;

        // Closing channel
        remote_file
            .close()
            .context("Error closing remote file handle!")?;
        Ok(())
    }
}
