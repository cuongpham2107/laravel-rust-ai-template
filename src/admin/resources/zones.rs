use halogen::form::{Form, FormData, Section, Select, TextInput, Textarea, Toggle};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::{Icon, Notification, Status};
use laravel::model::{create, update};

use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{Area, User, Zone, ZonePolicy};

#[halogen::resource(
    model = Zone,
    policy = ZonePolicy,
    simple,
    model_label = "Khu vực tính cước",
    plural_model_label = "Khu vực tính cước",
    slug = "zones",
    navigation_group = AdminNavGroup::FreightAndBilling,
    navigation_icon = Icon::LayoutGrid,
    navigation_label = "Khu vực tính cước",
    navigation_sort = 1,
    record_title_attribute = Zone::name
)]
impl halogen::ResourceHooks for ZoneResource {
    fn query(
        query: laravel::db::Builder<Zone>,
        _user: Option<&User>,
        _configuration: &(),
    ) -> laravel::db::Builder<Zone> {
        query.with_count(Zone::locations)
    }

    fn form(form: Form<Zone>) -> Form<Zone> {
        form.components((Section::new("Thông tin vùng tính cước").columns(2).schema((
            Select::relationship(Zone::area_id, Area::name)
                .label("Khu vực")
                .searchable()
                .preload()
                .required(),
            TextInput::new(Zone::code)
                .label("Mã vùng")
                .required()
                .max_length(255)
                .unique(),
            TextInput::new(Zone::name)
                .label("Tên vùng")
                .required()
                .max_length(255)
                .unique(),
            Toggle::new(Zone::is_active).label("Đang hoạt động").default(true),
            Textarea::new(Zone::notes).label("Ghi chú").column_span_full(),
        )),))
    }

    fn table(table: Table<Zone>) -> Table<Zone> {
        table
            .columns((
                TextColumn::new(Zone::code).label("Mã vùng").searchable().sortable(),
                TextColumn::new(Zone::name).label("Tên vùng").searchable().sortable(),
                TextColumn::relationship(Zone::area, Area::name)
                    .label("Khu vực")
                    .searchable()
                    .sortable(),
                TextColumn::count(Zone::locations).label("Số địa điểm"),
                IconColumn::new(Zone::is_active).label("Hoạt động").boolean(),
            ))
            .filters((
                SelectFilter::relationship(Zone::area, Area::name)
                    .label("Khu vực")
                    .searchable()
                    .preload(),
                TernaryFilter::new(Zone::is_active).label("Hoạt động"),
            ))
    }

    async fn create_record(data: FormData<Zone>, _user: &User) -> laravel::Result<Zone> {
        create!(Zone {
            area_id: data.get(Zone::area_id).unwrap_or_default(),
            code: data.get(Zone::code).unwrap_or_default(),
            name: data.get(Zone::name).unwrap_or_default(),
            notes: data.get(Zone::notes).flatten(),
            is_active: data.get(Zone::is_active).unwrap_or(true),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "code"))
    }

    async fn save_record(mut record: Zone, data: FormData<Zone>, _user: &User) -> laravel::Result<Zone> {
        update!(record {
            area_id: data.get(Zone::area_id).unwrap_or(record.area_id),
            code: data.get(Zone::code).unwrap_or_else(|| record.code.clone()),
            name: data.get(Zone::name).unwrap_or_else(|| record.name.clone()),
            notes: data.get(Zone::notes).unwrap_or_else(|| record.notes.clone()),
            is_active: data.get(Zone::is_active).unwrap_or(record.is_active),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "code"))?;

        Ok(record)
    }

    async fn delete_record(record: Zone, _user: &User) -> laravel::Result<()> {
        db_errors::map_delete(record.delete().await)
    }

    fn created_notification(_record: &Zone) -> Option<Notification> {
        Some(Notification::new("Đã tạo vùng").status(Status::Success))
    }

    fn saved_notification(_record: &Zone) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật vùng").status(Status::Success))
    }
}
