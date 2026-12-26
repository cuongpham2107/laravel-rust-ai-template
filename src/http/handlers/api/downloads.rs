use std::io::{Cursor, Write};

use laravel::http::Download;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::view::Html;
use zip::write::SimpleFileOptions;

use crate::models::{Trip, TripCheckpoint, TripPhoto, TripPolicy, User};

#[laravel::query]
pub struct ExportSignatureQuery {
    user_id: Option<u64>,
    user: Option<u64>,
}

pub async fn trip_photos_zip(
    Authenticated(user): Authenticated<User>,
    Params(trip_id): Params<u64>,
) -> laravel::Result<Download> {
    let trip = Trip::find(trip_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    user.authorize(TripPolicy::view, &trip).await?;

    let checkpoint_ids: Vec<u64> = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .get()
        .await?
        .into_iter()
        .map(|checkpoint| checkpoint.id)
        .collect();
    let photos = if checkpoint_ids.is_empty() {
        Vec::new()
    } else {
        TripPhoto::query()
            .filter(TripPhoto::trip_checkpoint_id.is_in(&checkpoint_ids))
            .order_by(TripPhoto::id.asc())
            .get()
            .await?
    };

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut cursor);
        let options = SimpleFileOptions::default();
        for photo in &photos {
            let bytes = storage::get(&photo.photo_path).await?;
            let file_name = std::path::Path::new(&photo.photo_path)
                .file_name()
                .and_then(|name| name.to_str())
                .map(|name| format!("{}-{name}", photo.id))
                .unwrap_or_else(|| format!("photo-{}.jpg", photo.id));
            writer
                .start_file(file_name, options)
                .map_err(|error| laravel::Error::msg(error.to_string()))?;
            writer
                .write_all(&bytes)
                .map_err(|error| laravel::Error::msg(error.to_string()))?;
        }
        writer
            .finish()
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
    }

    Ok(Download::new(
        format!("trip-{}-photos.zip", trip.id),
        cursor.into_inner(),
    )
    .content_type("application/zip"))
}

pub async fn trip_excel_export(
    Authenticated(user): Authenticated<User>,
    Params(export_id): Params<String>,
    Query(query): Query<ExportSignatureQuery>,
) -> laravel::Result<FileResponse> {
    let signed_user = query.user_id.or(query.user);
    if signed_user != Some(user.id) {
        return Err(laravel::abort_with(
            403,
            "Bạn không có quyền tải file xuất này.",
        ));
    }

    let path = format!("exports/trip-excel/{export_id}.xlsx");
    let file = storage::download(&path)?.name(format!("{export_id}.xlsx"));
    Ok(file)
}

pub async fn privacy_policy() -> Html {
    Html::raw(
        "<!doctype html><html lang=\"vi\"><head><meta charset=\"utf-8\"><title>Chính sách quyền riêng tư</title></head>\
         <body><h1>Chính sách quyền riêng tư</h1>\
         <p>Ứng dụng lái xe TMS-ASGT chỉ thu thập thông tin tài khoản, vị trí GPS trong ca làm việc và ảnh chứng từ chuyến đi \
         để phục vụ điều hành vận tải. Dữ liệu không được chia sẻ cho bên thứ ba ngoài mục đích vận hành đã nêu.</p>\
         <p>Liên hệ quản trị hệ thống để yêu cầu truy cập hoặc xóa tài khoản.</p></body></html>",
    )
}
