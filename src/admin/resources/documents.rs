use halogen::action::{ActionDefinition, Actions, ResourceAction, ResourceUrlAction};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{DatePicker, FileUpload, Form, FormData, Section, Select, TextInput, Textarea};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{Action, ActionResult, Color, HasOptions, Icon, Input, Notification, Status};
use laravel::auth::Access;
use laravel::db::Builder;
use laravel::model::{Relation, create, update};
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{Document, DocumentPolicy, DocumentType, Driver, User, Vehicle};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

fn vn_today() -> Date {
    laravel::now()
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid IANA timezone")
        .date()
}

fn is_driver_doc_type(doc_type: DocumentType) -> bool {
    matches!(
        doc_type,
        DocumentType::DrivingLicense
            | DocumentType::NationalId
            | DocumentType::AviationSecurity
            | DocumentType::DangerousGoodsCert
    )
}

fn validate_document_owner(data: &FormData<Document>, existing: Option<&Document>) -> laravel::Result<()> {
    let doc_type = data
        .get(Document::doc_type)
        .or_else(|| existing.map(|doc| doc.doc_type))
        .unwrap_or(DocumentType::Registration);
    let driver_id = match data.get(Document::driver_id) {
        Some(value) => value,
        None => existing.and_then(|doc| doc.driver_id),
    };
    let vehicle_id = match data.get(Document::vehicle_id) {
        Some(value) => value,
        None => existing.and_then(|doc| doc.vehicle_id),
    };

    match (driver_id.is_some(), vehicle_id.is_some()) {
        (true, true) | (false, false) => {
            return Err(InvalidInput::new()
                .with("vehicle_id", "Giấy tờ phải gắn với đúng một lái xe hoặc một xe.")
                .into());
        }
        (true, false) if !is_driver_doc_type(doc_type) => {
            return Err(InvalidInput::new()
                .with(
                    "doc_type",
                    "Loại giấy tờ này chỉ áp dụng cho xe, không áp dụng cho lái xe.",
                )
                .into());
        }
        (false, true) if is_driver_doc_type(doc_type) => {
            return Err(InvalidInput::new()
                .with(
                    "doc_type",
                    "Loại giấy tờ này chỉ áp dụng cho lái xe, không áp dụng cho xe.",
                )
                .into());
        }
        _ => {}
    }

    Ok(())
}

async fn search_drivers(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let trimmed = search.trim();
    let drivers = Driver::query()
        .with(Driver::user)
        .order_by(Driver::id.asc())
        .get()
        .await?;

    let mut results = Vec::new();
    for driver in drivers {
        let user = &*driver.user;
        let label = match &user.employee_code {
            Some(code) if !code.is_empty() => format!("{code} - {}", user.name),
            _ => user.name.clone(),
        };
        if trimmed.is_empty() || label.to_lowercase().contains(&trimmed.to_lowercase()) {
            results.push((driver.id, label));
            if results.len() >= 50 {
                break;
            }
        }
    }

    Ok(results)
}

async fn label_driver(id: u64) -> laravel::Result<Option<String>> {
    let Some(driver) = Driver::query().with(Driver::user).find(id).await? else {
        return Ok(None);
    };
    Ok(Some(match &driver.user.employee_code {
        Some(code) if !code.is_empty() => format!("{code} - {}", driver.user.name),
        _ => driver.user.name.clone(),
    }))
}

#[derive(Action)]
pub struct ImportDocumentsAction;

#[derive(Input, Serialize, Deserialize)]
pub struct ImportDocumentsInput {
    #[serde(default)]
    pub file: Option<String>,
}

impl ResourceAction<DocumentResource> for ImportDocumentsAction {
    type Input = ImportDocumentsInput;

    fn definition(
        definition: ActionDefinition<(), ImportDocumentsInput>,
    ) -> ActionDefinition<(), ImportDocumentsInput> {
        definition
            .label("Import Excel")
            .icon(Icon::Upload)
            .schema((FileUpload::new(ImportDocumentsInput::file)
                .label("Tệp Excel (.xlsx)")
                .accepted_file_types([
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                    "xlsx",
                ]),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(DocumentPolicy::create(user).await?.into())
    }

    async fn handle(user: &User, input: ImportDocumentsInput) -> laravel::Result<ActionResult> {
        let path = input
            .file
            .ok_or_else(|| InvalidInput::new().with("file", "Vui lòng chọn tệp Excel cần nhập."))?;
        let bytes = laravel::storage::get(&path).await?;
        let report = crate::services::imports::documents::import_vehicle_documents(&bytes, user).await?;
        Ok(ActionResult::notify(super::import_notification(
            "Nhập giấy tờ xe",
            report,
        )))
    }
}

#[halogen::resource(
    model = Document,
    policy = DocumentPolicy,
    simple,
    model_label = "Giấy tờ xe",
    plural_model_label = "Giấy tờ xe",
    slug = "documents",
    navigation_group = AdminNavGroup::Maintenance,
    navigation_icon = Icon::FileText,
    navigation_label = "Giấy tờ xe",
    navigation_sort = 3
)]
impl halogen::ResourceHooks for DocumentResource {
    fn query(query: Builder<Document>, _user: Option<&User>, _config: &()) -> Builder<Document> {
        query
            .filter(Document::is_not_deleted())
            .with((Document::vehicle, Document::driver.with(Driver::user)))
    }

    fn record_title(document: &Document) -> String {
        document
            .number
            .clone()
            .unwrap_or_else(|| format!("Giấy tờ #{}", document.id))
    }

    fn form(form: Form<Document>) -> Form<Document> {
        form.components((
            Section::new("Thông tin giấy tờ").columns(2).schema((
                Select::new(Document::doc_type)
                    .label("Loại giấy tờ")
                    .enum_options()
                    .required(),
                Select::relationship(Document::vehicle_id, Vehicle::plate_number)
                    .label("Xe")
                    .searchable()
                    .preload(),
                Select::new(Document::driver_id)
                    .label("Lái xe")
                    .search_results_with(search_drivers)
                    .option_label_with(label_driver),
                TextInput::new(Document::number).label("Số giấy tờ").max_length(255),
                TextInput::new(Document::issued_by).label("Nơi cấp").max_length(255),
                DatePicker::new(Document::issued_on).label("Ngày cấp"),
                DatePicker::new(Document::expires_on).label("Ngày hết hạn"),
                Select::new(Document::license_class).label("Hạng GPLX").enum_options(),
            )),
            Section::new("Gia hạn & ghi chú").columns(2).schema((
                TextInput::new(Document::renewal_cost)
                    .label("Chi phí gia hạn (VNĐ)")
                    .numeric()
                    .min_value(0.0),
                DatePicker::new(Document::last_renewed_on).label("Ngày gia hạn gần nhất"),
                Textarea::new(Document::notes).label("Ghi chú").column_span_full(),
            )),
        ))
    }

    fn infolist(infolist: Infolist<Document>) -> Infolist<Document> {
        infolist.components((
            TextEntry::computed("owner_display", |document: &Document| {
                if let Some(vehicle) = document.vehicle.as_ref() {
                    format!("Xe {}", vehicle.plate_number)
                } else if let Some(driver) = document.driver.as_ref() {
                    let user = driver.user.try_loaded();
                    let name = user.map_or_else(|| format!("#{}", driver.id), |user| user.name.clone());
                    format!("Lái xe {name}")
                } else {
                    String::new()
                }
            })
            .label("Xe / Lái xe"),
            TextEntry::new(Document::doc_type)
                .label("Loại giấy tờ")
                .badge()
                .labels(DocumentType::options()),
            TextEntry::new(Document::number).label("Số chứng chỉ"),
            TextEntry::new(Document::issued_by).label("Cơ quan cấp"),
            TextEntry::new(Document::issued_on).label("Ngày cấp").date(),
            TextEntry::new(Document::expires_on).label("Ngày hết hạn").date(),
            TextEntry::new(Document::license_class).label("Hạng GPLX"),
            TextEntry::new(Document::renewal_cost).label("Chi phí gia hạn"),
            TextEntry::new(Document::last_renewed_on)
                .label("Lần gia hạn cuối")
                .date(),
            TextEntry::new(Document::notes).label("Ghi chú"),
        ))
    }

    fn table(table: Table<Document>) -> Table<Document> {
        table
            .columns((
                TextColumn::new(Document::doc_type)
                    .label("Loại giấy tờ")
                    .badge()
                    .labels(DocumentType::options()),
                TextColumn::new(Document::number).label("Số giấy tờ").searchable(),
                TextColumn::computed("owner_display", |document: &Document| {
                    if let Some(vehicle) = document.vehicle.as_ref() {
                        format!("Xe {}", vehicle.plate_number)
                    } else if let Some(driver) = document.driver.as_ref() {
                        let name = driver
                            .user
                            .try_loaded()
                            .map_or_else(|| format!("#{}", driver.id), |u| u.name.clone());
                        format!("Lái xe {name}")
                    } else {
                        String::new()
                    }
                })
                .label("Đối tượng"),
                TextColumn::new(Document::expires_on)
                    .label("Ngày hết hạn")
                    .date()
                    .sortable(),
                TextColumn::computed("days_remaining", |document: &Document| {
                    let Some(expires_on) = document.expires_on else {
                        return String::new();
                    };
                    let days = (expires_on - vn_today()).get_days();
                    if days > 0 {
                        format!("{days} ngày")
                    } else if days == 0 {
                        "Hôm nay".to_owned()
                    } else {
                        format!("Quá hạn {} ngày", -days)
                    }
                })
                .label("Còn lại"),
            ))
            .filters((
                SelectFilter::new(Document::doc_type)
                    .label("Loại giấy tờ")
                    .enum_options(),
                SelectFilter::query("expiring_days")
                    .label("Sắp hết hạn")
                    .options([
                        ("7", "Trong 7 ngày"),
                        ("15", "Trong 15 ngày"),
                        ("30", "Trong 30 ngày"),
                        ("expired", "Đã hết hạn"),
                    ])
                    .query_with(|query: Builder<Document>, _user: &User, values: &[String]| {
                        let Some(choice) = values.first().map(String::as_str) else {
                            return query;
                        };
                        let today = vn_today();
                        match choice {
                            "expired" => {
                                query.filter(Document::expires_on.is_not_null() & Document::expires_on.lt(today))
                            }
                            days_str => {
                                let Ok(days) = days_str.parse::<i64>() else {
                                    return query;
                                };
                                let until = today.checked_add(days.days()).unwrap_or(today);
                                query.filter(
                                    Document::expires_on.is_not_null()
                                        & Document::expires_on.ge(today)
                                        & Document::expires_on.le(until),
                                )
                            }
                        }
                    }),
                SelectFilter::query("owner_type")
                    .label("Đối tượng")
                    .options([("vehicle", "Xe"), ("driver", "Lái xe")])
                    .query_with(|query: Builder<Document>, _user: &User, values: &[String]| {
                        match values.first().map(String::as_str) {
                            Some("vehicle") => query.filter(Document::vehicle_id.is_not_null()),
                            Some("driver") => query.filter(Document::driver_id.is_not_null()),
                            _ => query,
                        }
                    }),
            ))
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions.add_resource_action::<ImportDocumentsAction>().add_resource_url(
            ResourceUrlAction::new("Tải file mẫu")
                .icon(Icon::Download)
                .color(Color::Gray)
                .url_with(|_user: &User| Ok("/admin/documents/template".to_owned())),
        )
    }

    async fn mutate_before_create(data: &mut FormData<Document>, _input: &(), user: &User) -> laravel::Result<()> {
        validate_document_owner(data, None)?;
        data.insert(Document::created_by, Some(user.id));
        Ok(())
    }

    async fn mutate_before_save(
        data: &mut FormData<Document>,
        record: &Document,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<()> {
        validate_document_owner(data, Some(record))
    }

    async fn create_record(data: FormData<Document>, user: &User) -> laravel::Result<Document> {
        create!(Document {
            driver_id: data.get(Document::driver_id).flatten(),
            vehicle_id: data.get(Document::vehicle_id).flatten(),
            doc_type: data.get(Document::doc_type).unwrap_or(DocumentType::Registration),
            number: data.get(Document::number).flatten(),
            issued_by: data.get(Document::issued_by).flatten(),
            issued_on: data.get(Document::issued_on).flatten(),
            expires_on: data.get(Document::expires_on).flatten(),
            license_class: data.get(Document::license_class).flatten(),
            renewal_cost: data.get(Document::renewal_cost).flatten(),
            last_renewed_on: data.get(Document::last_renewed_on).flatten(),
            notes: data.get(Document::notes).flatten(),
            created_by: data.get(Document::created_by).flatten().or(Some(user.id)),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "doc_type"))
    }

    async fn save_record(mut record: Document, data: FormData<Document>, _user: &User) -> laravel::Result<Document> {
        update!(record {
            driver_id: data.get(Document::driver_id).unwrap_or(record.driver_id),
            vehicle_id: data.get(Document::vehicle_id).unwrap_or(record.vehicle_id),
            doc_type: data.get(Document::doc_type).unwrap_or(record.doc_type),
            number: data.get(Document::number).unwrap_or_else(|| record.number.clone()),
            issued_by: data
                .get(Document::issued_by)
                .unwrap_or_else(|| record.issued_by.clone()),
            issued_on: data.get(Document::issued_on).unwrap_or(record.issued_on),
            expires_on: data.get(Document::expires_on).unwrap_or(record.expires_on),
            license_class: data.get(Document::license_class).unwrap_or(record.license_class),
            renewal_cost: data
                .get(Document::renewal_cost)
                .unwrap_or_else(|| record.renewal_cost.clone()),
            last_renewed_on: data.get(Document::last_renewed_on).unwrap_or(record.last_renewed_on),
            notes: data.get(Document::notes).unwrap_or_else(|| record.notes.clone()),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "doc_type"))?;

        Ok(record)
    }

    async fn delete_record(record: Document, _user: &User) -> laravel::Result<()> {
        db_errors::map_delete(record.delete().await)
    }

    fn created_notification(_record: &Document) -> Option<Notification> {
        Some(Notification::new("Đã tạo giấy tờ").status(Status::Success))
    }

    fn saved_notification(_record: &Document) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật giấy tờ").status(Status::Success))
    }
}
