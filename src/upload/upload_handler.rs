use crate::{
    config::Config,
    upload::{
        protocols::sftp::{SFTPModule, SFTPModuleBuilder},
        utils::file_name::generate_backup_name,
    },
};
use anyhow::anyhow;
use std::path::Path;
use url::Url;

#[derive(Clone)]
pub(crate) enum UploadMode {
    File,
    Smb,
    Sftp,
}

pub(crate) fn get_upload_mode(remote_str: &str) -> anyhow::Result<UploadMode> {
    let url: Url = Url::parse(remote_str).expect("Could not parse remote URL!");
    let upload_mode = match url.scheme() {
        "file" => UploadMode::File,
        "sftp" => UploadMode::Sftp,
        "smb" => UploadMode::Smb,
        _ => return Err(anyhow!("Unknown upload mode: {}", url.scheme())),
    };
    Ok(upload_mode)
}

pub(crate) async fn upload_file(
    file_path: &Path,
    upload_mode: &UploadMode,
    config: &Config,
) -> anyhow::Result<()> {
    log::info!("Starting upload...");
    let backup_name = generate_backup_name(file_path)?;
    match upload_mode {
        UploadMode::File => {
            crate::upload::protocols::file_copy::file_copy_backup(file_path, config)?;
        }
        UploadMode::Smb => {
            Box::pin(crate::upload::protocols::smb::upload_smb(file_path, config)).await?;
        }
        UploadMode::Sftp => {
            let sftp_module: SFTPModule = SFTPModuleBuilder::new(file_path, config)
                .host()?
                .port()?
                .username()?
                .upload_buffer_size()?
                .session()?
                .sftp_session()?
                .build();
            sftp_module.upload_backup(&backup_name);
        }
    }
    log::info!("Upload finished!");
    Ok(())
}
