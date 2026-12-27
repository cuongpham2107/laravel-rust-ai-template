use laravel::queue::{Queueable, callback, job};
use laravel::storage;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::services::exports::driver_km::export_driver_monthly_km_xlsx_filtered;
use crate::services::exports::trips::{TripExportRow, build_trip_export_rows, render_trips_xlsx};

/// Job nền tính một lô chuyến của bảng tổng hợp chuyến và ghi tạm ra `laravel::storage`.
#[derive(Queueable)]
pub struct BuildTripExcelChunkJob {
    pub export_id: String,
    pub chunk_index: usize,
    pub trip_ids: Vec<u64>,
}

#[job]
impl BuildTripExcelChunkJob {
    pub async fn handle(self) -> laravel::Result<()> {
        let rows = build_trip_export_rows(&self.trip_ids).await?;
        let json = serde_json::to_vec(&rows)?;

        storage::put(&chunk_path(&self.export_id, self.chunk_index), json).await?;

        Ok(())
    }
}

/// Job nền ghép các lô đã tính thành một file `.xlsx` duy nhất rồi xóa file tạm.
#[derive(Queueable)]
pub struct FinalizeTripExcelExportJob {
    pub export_id: String,
    pub total_chunks: usize,
    pub output_path: String,
}

#[job]
impl FinalizeTripExcelExportJob {
    pub async fn handle(self) -> laravel::Result<()> {
        let mut rows: Vec<TripExportRow> = Vec::new();
        for chunk_index in 0..self.total_chunks {
            let bytes = storage::get(&chunk_path(&self.export_id, chunk_index)).await?;
            let mut chunk: Vec<TripExportRow> = serde_json::from_slice(&bytes)?;
            rows.append(&mut chunk);
        }

        let xlsx_bytes = render_trips_xlsx(&rows)?;
        storage::put(&self.output_path, xlsx_bytes).await?;

        for chunk_index in 0..self.total_chunks {
            storage::delete(&chunk_path(&self.export_id, chunk_index)).await?;
        }

        Ok(())
    }
}

/// Tham số phụ của một yêu cầu xuất KM nền, ghi cạnh file đích để job vẫn nhận lọc biển số.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExportDriverMonthlyKmRequest {
    #[serde(default)]
    pub plate: Option<String>,
}

#[must_use]
pub fn driver_km_export_request_path(output_path: &str) -> String {
    format!("{output_path}.request.json")
}

/// Job nền xuất báo cáo km tháng theo lái xe ra file `.xlsx` trong `laravel::storage`.
#[derive(Queueable)]
pub struct ExportDriverMonthlyKmExcelJob {
    pub from: Date,
    pub to: Date,
    pub output_path: String,
}

#[job]
impl ExportDriverMonthlyKmExcelJob {
    pub async fn handle(self) -> laravel::Result<()> {
        let request_path = driver_km_export_request_path(&self.output_path);
        let plate = if storage::exists(&request_path).await? {
            let bytes = storage::get(&request_path).await?;
            let request: ExportDriverMonthlyKmRequest = serde_json::from_slice(&bytes)?;
            let _ = storage::delete(&request_path).await;
            request.plate
        } else {
            None
        };
        let xlsx_bytes = export_driver_monthly_km_xlsx_filtered(self.from, self.to, plate.as_deref()).await?;
        storage::put(&self.output_path, xlsx_bytes).await?;

        Ok(())
    }
}

fn chunk_path(export_id: &str, chunk_index: usize) -> String {
    format!("exports/trips/{export_id}/chunk-{chunk_index}.json")
}

/// Đẩy `FinalizeTripExcelExportJob` sau khi mọi lô trong `queue::batch` đã xong.
#[callback]
pub async fn finalize_trip_excel_export(
    export_id: String,
    total_chunks: usize,
    output_path: String,
) -> laravel::Result<()> {
    FinalizeTripExcelExportJob {
        export_id,
        total_chunks,
        output_path,
    }
    .dispatch()
    .await?;

    Ok(())
}
