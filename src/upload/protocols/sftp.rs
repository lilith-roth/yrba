use anyhow::{Context, anyhow};
use ssh2::{DisconnectCode, Session, Sftp};
use std::{
    fs::File,
    io::BufReader,
    net::TcpStream,
    path::{Path, PathBuf},
};
use url::Url;

pub struct SFTPModule {
    file_path: PathBuf,
    remote_path: String,
    upload_buffer_size: usize,
    session: Session,
    sftp_session: Sftp,
    remote_file_session: Option<ssh2::File>,
}

pub struct SFTPModuleBuilder {
    file_path: PathBuf,
    host: Option<String>,
    port: Option<u16>,
    remote_path: String,
    compression_enabled: bool,
    upload_buffer_size: Option<usize>,
    username: Option<String>,
    password: Option<String>,
    public_key_path: Option<String>,
    private_key_path: Option<String>,
    private_key_password: Option<String>,
}

impl SFTPModuleBuilder {
    pub fn new(
        file_path: &Path,
        remote_path: &str,
        compression_enabled: bool,
        password: Option<String>,
        public_key_path: Option<String>,
        private_key_path: Option<String>,
        private_key_password: Option<String>,
    ) -> SFTPModuleBuilder {
        SFTPModuleBuilder {
            host: None,
            port: None,
            username: None,
            password: password,
            public_key_path: public_key_path,
            private_key_path: private_key_path,
            private_key_password: private_key_password,
            file_path: file_path.into(),
            remote_path: remote_path.to_string(),
            compression_enabled: compression_enabled,
            upload_buffer_size: None,
        }
    }

    /// Dissects the remote url into host, port & username, and stores it
    ///
    /// # Arguments
    /// * `remote_url`                - Remote url in the form of: `sftp://username@host:port`
    pub fn remote_url(mut self, remote_url: Url) -> anyhow::Result<SFTPModuleBuilder> {
        self.host = Some(
            remote_url
                .host_str()
                .expect("Could not retrieve remote host from URL!")
                .to_string(),
        );
        let port: u16 = remote_url.port().unwrap_or(22);
        self.port = Some(port);
        let mut username: String = remote_url.username().to_string();
        if username.is_empty() {
            username = whoami::username()
                .context("No username specified and could not retrieve system username!")?;
        }
        self.username = Some(username);
        Ok(self)
    }

    /// Sets the upload buffer size
    ///
    /// # Arguments
    /// * `upload_buffer_size`      - Buffer size in bytes
    pub fn upload_buffer_size(
        mut self,
        upload_buffer_size: usize,
    ) -> anyhow::Result<SFTPModuleBuilder> {
        self.upload_buffer_size = Some(upload_buffer_size);
        Ok(self)
    }

    /// Creates a new SFTP session
    /// Requires the remote server to support SFTP
    ///
    /// # Arguments
    /// * `ssh_session`             - Configured & authenticated SSH session
    fn sftp_session(ssh_session: &Session) -> anyhow::Result<Sftp> {
        let sftp_session: Sftp = ssh_session
            .sftp()
            .context("Could not create SFTP session! Make sure the remote server supports SFTP.")?;
        Ok(sftp_session)
    }

    pub fn build(self) -> anyhow::Result<SFTPModule> {
        let ssh_session: Session = self.setup_ssh_session()?;
        Self::authenticate_ssh(
            &self.username.expect("No SSH username defined!"),
            self.password.as_deref(),
            self.public_key_path.as_deref(),
            self.private_key_path.as_deref(),
            self.private_key_password.as_deref(),
            &ssh_session,
        )?;
        let sftp_session = Self::sftp_session(&ssh_session)?;
        Ok(SFTPModule {
            file_path: self.file_path,
            remote_path: self.remote_path,
            upload_buffer_size: self
                .upload_buffer_size
                .expect("Upload buffer size was not set when instantiating SFTP module!"),
            session: ssh_session,
            sftp_session: sftp_session,
            remote_file_session: None,
        })
    }

    /// Tries to authenticate against the remote SSH server using username and a private key
    ///
    /// # Arguments
    /// * `username`                - Username to authenticate with
    /// * `public_key_path`         - User public key to authenticate with
    /// * `private_key_path`        - User private key to authenticate with
    /// * `private_key_password`    - Potentially defined password to unlock private key
    /// * `ssh_session`             - Configured SSH session to authenticate
    fn authenticate_ssh_keys(
        username: &str,
        public_key_path: &str,
        private_key_path: &str,
        private_key_password: Option<&str>,
        ssh_session: &Session,
    ) -> anyhow::Result<()> {
        let pub_path = PathBuf::from(shellexpand::tilde(public_key_path).as_ref());
        let priv_path = PathBuf::from(shellexpand::tilde(private_key_path).as_ref());

        log::info!("Trying SFTP private key authentication...");

        ssh_session.userauth_pubkey_file(
            username,
            Some(&pub_path),
            &priv_path,
            private_key_password,
        )?;

        log::debug!("SFTP private key authentication succeded");

        Ok(())
    }

    /// Tries to authenticate against the remote SSH server using username & password
    ///
    /// # Arguments
    /// * `username`            - Username to authenticate with
    /// * `password`            - User password to authenticate with
    /// * `ssh_session`         - Configured SSH session to authenticate
    fn authenticate_ssh_password(
        username: &str,
        password: &str,
        ssh_session: &Session,
    ) -> anyhow::Result<()> {
        log::info!("Trying SFTP password authentication...");
        ssh_session.userauth_password(username, password)?;

        log::debug!("SFTP password authentication succeded");

        Ok(())
    }

    /// Authenticates the SSH session
    ///
    /// # Arguments
    /// * `username`                - Username to log in with
    /// * `password`                - Potentially defined user password
    /// * `public_key_path`         - Potentially defined path to users private key for authentication
    /// * `private_key_password`    - Potentially defined password for the users private key
    /// * `ssh_session`             - SSH session to authenticate
    fn authenticate_ssh(
        username: &str,
        password: Option<&str>,
        public_key_path: Option<&str>,
        private_key_path: Option<&str>,
        private_key_password: Option<&str>,
        ssh_session: &Session,
    ) -> anyhow::Result<()> {
        // Try public key auth
        if let Some(pub_path) = public_key_path
            && let Some(priv_path) = private_key_path
        {
            let mut priv_pwd = private_key_password.as_deref();
            if priv_pwd == Some("") {
                priv_pwd = None;
            }
            if let Err(err) =
                Self::authenticate_ssh_keys(username, pub_path, priv_path, priv_pwd, ssh_session)
            {
                log::error!(
                    "SFTP public key authentication failed: {err}\nFalling back to password authentication..."
                );
            } else {
                return Ok(());
            }
        } else if public_key_path.is_some() && private_key_path.is_none() {
            log::error!("SFTP public key configured, but private key is missing!");
        } else if public_key_path.is_none() && private_key_path.is_some() {
            log::error!("SFTP private key configured, but public key is missing!");
        }

        // Try password auth
        if let Some(password) = password.as_deref()
            && !password.is_empty()
        {
            if let Err(err) = Self::authenticate_ssh_password(username, password, ssh_session) {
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
    fn setup_ssh_session(&self) -> anyhow::Result<Session> {
        let host = self
            .host
            .as_ref()
            .expect("Host has the be set earlier by calling the `host()` function!");
        let port = self
            .port
            .expect("Port has to be set earlier by calling the `port()` function!");
        let compression_enabled = self.compression_enabled;
        // Connect to SSH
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
        // Closing file writer channel
        if self.remote_file_session.is_some() {
            if let Err(err) = self.remote_file_session.as_mut().unwrap().close() {
                log::warn!("Error while closing remote file session!\n{err:?}");
            }
        }

        // Disconnect from SSH Server
        if let Err(err) = self.session.disconnect(
            Some(DisconnectCode::ByApplication),
            "Drop for SFTPModule called!",
            None,
        ) {
            log::warn!("Issue occurred during disconnecting from SSH server!\n{err:?}")
        }
    }
}

impl SFTPModule {
    /// Deletes oldest backups on SFTP remote, and keeps N newest
    ///
    /// # Arguments
    /// * `n`                   - Amount of backups to keep
    /// * `backup_name_stem`    - Stem of the backup name, used to identify the backups on remote
    /// * `remote_path`         - Path on remote to the directory containing backups
    pub fn delete_old_backups(
        &self,
        n: u16,
        backup_name_stem: &str,
        remote_path: &str,
    ) -> anyhow::Result<&SFTPModule> {
        let mut dir_content = self
            .sftp_session
            .readdir(remote_path)
            .context("Could not read remote backup directory content!")?;
        dir_content.sort_by_key(|x| x.0.file_name().unwrap_or_default().to_os_string());

        let mut skip_counter = n;
        for (path, stat) in &dir_content {
            let file_name = path
                .file_name()
                .ok_or_else(|| anyhow!("Could not retrieve remote file name for deletion!"))?
                .to_string_lossy();

            if !stat.is_file() || !file_name.contains(backup_name_stem) {
                continue;
            }
            if skip_counter > 0 {
                skip_counter -= 1;
                continue;
            }

            log::debug!("Deleting old backup: {path:?} - {stat:?}");
            self.sftp_session
                .unlink(&path)
                .context("Could not delete old backup: {x:?}")?;
        }

        Ok(self)
    }

    /// Uploads the backup, to be called by `upload_sftp` above
    ///
    /// # Arguments
    /// * `backup_name`         - File name of the backup to upload
    pub fn upload_backup(&mut self, backup_name: &str) -> anyhow::Result<&mut SFTPModule> {
        // Make sure remote directory exists
        self.create_remote_directory()?;

        // Read file into buffer
        let file: File = File::open(&self.file_path).context("Failed to open file to upload!")?;
        let mut buf_reader: BufReader<File> =
            BufReader::with_capacity(self.upload_buffer_size, file);

        // Write file to remote
        let remote_file_path: PathBuf = Path::join(Path::new(&self.remote_path), backup_name);
        log::debug!("Uploading to {}", remote_file_path.display());
        self.remote_file_session = Some(
            self.sftp_session
                .create(&remote_file_path)
                .context("Could not create file on remote!")?,
        );
        std::io::copy(
            &mut buf_reader,
            self.remote_file_session
                .as_mut()
                .expect("Remote file session could not be established!"),
        )
        .context("Could not write file to remote!")?;

        Ok(self)
    }

    /// Creates the directory on the remote SFTP server
    fn create_remote_directory(&self) -> anyhow::Result<&SFTPModule> {
        let mut creation_dir: String = String::new();
        for remote_dir in self.remote_path.split('/') {
            if remote_dir.is_empty() {
                continue;
            }
            creation_dir = creation_dir.clone() + "/" + remote_dir;
            let dir_result = self.sftp_session.opendir(&creation_dir);
            if dir_result.is_err_and(|err| err.code() == ssh2::ErrorCode::SFTP(2)) {
                self.sftp_session
                    .mkdir(creation_dir.as_ref(), 0o700)
                    .map_err(|err| anyhow!("Could not create remote backup directory: {err:?}"))?;
            }
        }
        Ok(self)
    }
}
