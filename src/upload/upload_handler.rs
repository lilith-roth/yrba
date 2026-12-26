use crate::{
    config::Config,
    upload::{
        protocols::sftp::{SFTPModule, SFTPModuleBuilder},
        utils::file_name::{generate_backup_name, get_backup_name_stem},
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
    let backup_name_stem = get_backup_name_stem(file_path)?;
    match upload_mode {
        UploadMode::File => {
            crate::upload::protocols::file_copy::file_copy_backup(file_path, config)?;
        }
        UploadMode::Smb => {
            Box::pin(crate::upload::protocols::smb::upload_smb(file_path, config)).await?;
        }
        UploadMode::Sftp => {
            let sftp_config = config.sftp.as_ref().expect("No SFTP configuration set!");
            let remote_url: Url = Url::parse(&config.remote).expect("NO PARSE!"); //.context("Could not parse remote URL!")?;
            let upload_buffer_size_raw =
                sftp_config.file_buffer_size.as_deref().unwrap_or("128 MiB");
            let upload_buffer_size = usize::try_from(
                size::Size::from_str(upload_buffer_size_raw)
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
            let remote_path: &str = remote_url.path();
            let compression_enabled: bool = sftp_config.compression_enabled.unwrap_or(true);
            let mut sftp_module: SFTPModule = SFTPModuleBuilder::new(
                file_path,
                remote_path,
                compression_enabled,
                sftp_config.password.clone(),
                sftp_config.public_key_path.clone(),
                sftp_config.private_key_path.clone(),
                sftp_config.private_key_password.clone(),
            )
            .remote_url(remote_url.clone())?
            .upload_buffer_size(upload_buffer_size)?
            .build()?;
            sftp_module.upload_backup(&backup_name)?;
            sftp_module.delete_old_backups(
                config.amount_of_backups_to_keep,
                &backup_name_stem,
                remote_path,
            )?;
        }
    }
    log::info!("Upload finished!");
    Ok(())
}
