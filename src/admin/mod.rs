pub mod pages;
pub mod resources;

use halogen::i18n::Label;
use halogen::schema::{Autocomplete, Checkbox, Component, FieldBase, Form, TextInput, TextInputType};
use halogen::widgets::Widgets;
use halogen::{Admin, Dashboard, Icon, NavigationGroup, NavigationItem, Panel, PanelPage};
use halogen_react::React;
use laravel::auth::Auth;
use laravel::hash;
use laravel::http::{Next, middleware};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::actions::auth;
use crate::models::{
    AdminPolicy, AreaPolicy, CustomerPolicy, DocumentPolicy, DriverPolicy, DriverShiftPolicy, FeeRatePolicy,
    FeeTypePolicy, FreightRatePolicy, LocationPolicy, OrderPolicy, OvertimeRegistrationPolicy, RouteTravelTimePolicy,
    TripChargePolicy, TripKmReportPolicy, TripPolicy, TripSettlementPolicy, User, VehicleMaintenanceJobPolicy,
    VehiclePolicy, WaitingFeeRatePolicy, ZonePolicy,
};

use self::resources::{RoleResource, StaffAccountResource};

#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum AdminNavGroup {
    #[label("Tổng quan")]
    Overview,
    #[label("Vận hành")]
    Operations,
    #[label("Cước vận chuyển")]
    FreightAndBilling,
    #[label("Quản lý")]
    Management,
    #[label("Hoạt động")]
    Activities,
    #[label("Bảo dưỡng")]
    Maintenance,
    #[label("Cấu hình")]
    Configuration,
}

pub struct AdminDashboard;

impl PanelPage for AdminDashboard {
    type User = User;
    const SLUG: &'static str = "";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::LayoutDashboard);
    const SHOULD_REGISTER_NAVIGATION: bool = false;

    fn title() -> Label {
        "Tổng quan".into()
    }

    fn navigation_label() -> Label {
        "Bảng điều khiển".into()
    }

    fn navigation_group() -> Option<Label> {
        Some(AdminNavGroup::Overview.into())
    }
}

impl Dashboard for AdminDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User, ()>) -> Widgets<User, ()> {
        widgets
    }
}

#[laravel::input]
#[validate(anyone)]
struct AdminLoginInput {
    #[serde(default)]
    identifier: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    password: String,
    #[serde(default)]
    remember: bool,
}

fn login_form_schema() -> Form {
    let identifier = TextInput {
        field: FieldBase {
            name: "identifier".to_owned(),
            label: "Email / Số điện thoại / Mã nhân viên".to_owned(),
            required: true,
            autofocus: true,
            ..Default::default()
        },
        autocomplete: Some(Autocomplete::Username),
        ..Default::default()
    };

    let password = TextInput {
        field: FieldBase {
            name: "password".to_owned(),
            label: "Mật khẩu".to_owned(),
            required: true,
            ..Default::default()
        },
        input_type: Some(TextInputType::Password),
        revealable: true,
        autocomplete: Some(Autocomplete::CurrentPassword),
        ..Default::default()
    };

    let remember = Checkbox {
        field: FieldBase {
            name: "remember".to_owned(),
            label: "Ghi nhớ đăng nhập".to_owned(),
            ..Default::default()
        },
        accepted: false,
    };

    Form {
        components: vec![
            Component::from(identifier),
            Component::from(password),
            Component::from(remember),
        ],
        ..Default::default()
    }
}

#[laravel::auth::page(login)]
pub async fn show_login(auth: Auth<User>) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && user.can_access_admin_panel().await?
    {
        return Ok(Redirect::to("/admin").into_response());
    }

    let form = login_form_schema();
    Ok(inertia::render(
        "Halogen/Auth/Login",
        props! {
            iconNodes => Map::<String, Value>::new(),
            form,
            url => "/admin/login",
            requestPasswordResetUrl => Option::<String>::None,
            passkeyLoginUrl => Option::<String>::None,
            registrationUrl => Option::<String>::None,
            socialProviders => Vec::<Value>::new(),
        },
    )
    .without_ssr()
    .into_response())
}

pub async fn login(auth: Auth<User>, mut request: Request) -> laravel::Result<Redirect> {
    request.load_input().await?;
    let input: AdminLoginInput = request.parse()?;
    let raw_identifier = if input.identifier.trim().is_empty() {
        input.email.trim().to_owned()
    } else {
        input.identifier.trim().to_owned()
    };

    if raw_identifier.is_empty() || input.password.is_empty() {
        return Err(InvalidInput::new()
            .with("identifier", "Vui lòng nhập thông tin đăng nhập và mật khẩu.")
            .into());
    }

    let network = request.ip_network();
    let ident_bucket = format!("admin_login:{}|{network}", raw_identifier.to_lowercase());
    let ip_bucket = format!("admin_login_ip:{network}");
    let limit = Limit::per_minute(5);

    rate_limit::check(&ident_bucket, limit).await??;
    rate_limit::check(&ip_bucket, limit).await??;

    let candidate = auth::resolve_active_user(&raw_identifier).await?;
    let verified = match candidate {
        Some(user) if hash::check(&input.password, &user.password).await && user.can_access_admin_panel().await? => {
            Some(user)
        }
        _ => None,
    };

    let Some(user) = verified else {
        rate_limit::hit(&ident_bucket, limit).await?;
        rate_limit::hit(&ip_bucket, limit).await?;
        return Err(InvalidInput::new()
            .with(
                "identifier",
                "Thông tin đăng nhập không chính xác hoặc tài khoản không có quyền truy cập.",
            )
            .into());
    };

    rate_limit::clear(&ident_bucket).await?;
    auth.login(&user).remember(input.remember).await?;
    halogen::accounts::record_login(request.session()?, &user)?;

    Ok(Redirect::to("/admin"))
}

#[middleware]
async fn reject_out_of_range_ids(request: Request, next: Next) -> laravel::Result<Response> {
    if request.uri().path().split('/').any(|segment| {
        !segment.is_empty() && segment.bytes().all(|b| b.is_ascii_digit()) && segment.parse::<i64>().is_err()
    }) {
        laravel::abort!(404);
    }

    Ok(next.run(request).await)
}

pub fn panel() -> Panel<User, Admin> {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .locale("vi")
        .timezone("Asia/Ho_Chi_Minh")
        .database_transactions()
        .without_login()
        .auth_middleware(reject_out_of_range_ids)
        .dashboard::<AdminDashboard>()
        .navigation_groups([
            NavigationGroup::new(AdminNavGroup::Overview),
            NavigationGroup::new(AdminNavGroup::Operations),
            NavigationGroup::new(AdminNavGroup::FreightAndBilling),
            NavigationGroup::new(AdminNavGroup::Management),
            NavigationGroup::new(AdminNavGroup::Activities),
            NavigationGroup::new(AdminNavGroup::Maintenance),
            NavigationGroup::new(AdminNavGroup::Configuration),
        ])
        .resource::<RoleResource>()
        .resource::<StaffAccountResource>()
        .navigation_item(
            NavigationItem::new("Bảng điều hành")
                .url("/admin")
                .icon(Icon::LayoutDashboard)
                .group(AdminNavGroup::Overview)
                .visible_for(AdminPolicy::view_dashboard),
        )
        .navigation_item(
            NavigationItem::new("Đơn hàng")
                .url("/admin/orders")
                .icon(Icon::Package)
                .group(AdminNavGroup::Operations)
                .visible_for(OrderPolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Chuyến đi")
                .url("/admin/trips")
                .icon(Icon::Truck)
                .group(AdminNavGroup::Operations)
                .visible_for(TripPolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Ca trực")
                .url("/admin/driver-shifts")
                .icon(Icon::Clock)
                .group(AdminNavGroup::Operations)
                .visible_for(DriverShiftPolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Đăng ký tăng ca")
                .url("/admin/overtime-registrations")
                .icon(Icon::CalendarPlus)
                .group(AdminNavGroup::Operations)
                .visible_for(OvertimeRegistrationPolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Báo sai km")
                .url("/admin/trip-km-reports")
                .icon(Icon::Gauge)
                .group(AdminNavGroup::Operations)
                .visible_for(TripKmReportPolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Bảng giá cước")
                .url("/admin/freight-rates")
                .icon(Icon::BadgeDollarSign)
                .group(AdminNavGroup::FreightAndBilling)
                .visible_for(FreightRatePolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Bảng phí chờ")
                .url("/admin/waiting-fee-rates")
                .icon(Icon::Hourglass)
                .group(AdminNavGroup::FreightAndBilling)
                .visible_for(WaitingFeeRatePolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Loại phí")
                .url("/admin/fee-types")
                .icon(Icon::Tags)
                .group(AdminNavGroup::FreightAndBilling)
                .visible_for(FeeTypePolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Đơn giá phí khác")
                .url("/admin/fee-rates")
                .icon(Icon::Coins)
                .group(AdminNavGroup::FreightAndBilling)
                .visible_for(FeeRatePolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Định mức tuyến")
                .url("/admin/route-travel-times")
                .icon(Icon::Timer)
                .group(AdminNavGroup::FreightAndBilling)
                .visible_for(RouteTravelTimePolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Cước tạm tính")
                .url("/admin/trip-charges")
                .icon(Icon::Receipt)
                .group(AdminNavGroup::FreightAndBilling)
                .visible_for(TripChargePolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Chốt cước")
                .url("/admin/trip-settlements")
                .icon(Icon::Wallet)
                .group(AdminNavGroup::FreightAndBilling)
                .visible_for(TripSettlementPolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Khu vực")
                .url("/admin/areas")
                .icon(Icon::Map)
                .group(AdminNavGroup::Management)
                .visible_for(AreaPolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Vùng")
                .url("/admin/zones")
                .icon(Icon::MapPin)
                .group(AdminNavGroup::Management)
                .visible_for(ZonePolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Địa điểm")
                .url("/admin/locations")
                .icon(Icon::Navigation)
                .group(AdminNavGroup::Management)
                .visible_for(LocationPolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Khách hàng")
                .url("/admin/customers")
                .icon(Icon::Building)
                .group(AdminNavGroup::Management)
                .visible_for(CustomerPolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Xe")
                .url("/admin/vehicles")
                .icon(Icon::CarFront)
                .group(AdminNavGroup::Management)
                .visible_for(VehiclePolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Giấy tờ")
                .url("/admin/documents")
                .icon(Icon::FileText)
                .group(AdminNavGroup::Management)
                .visible_for(DocumentPolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Lái xe")
                .url("/admin/drivers")
                .icon(Icon::Users)
                .group(AdminNavGroup::Management)
                .visible_for(DriverPolicy::view_any),
        )
        .navigation_item(
            NavigationItem::new("Nhật ký hoạt động")
                .url("/admin/activity-log")
                .icon(Icon::Activity)
                .group(AdminNavGroup::Activities)
                .visible_for(AdminPolicy::view_activity_log),
        )
        .navigation_item(
            NavigationItem::new("Bản đồ trực tiếp")
                .url("/admin/google-map-tracking")
                .icon(Icon::MapPin)
                .group(AdminNavGroup::Activities)
                .visible_for(AdminPolicy::view_google_map),
        )
        .navigation_item(
            NavigationItem::new("Phiếu bảo dưỡng")
                .url("/admin/vehicle-maintenance-jobs")
                .icon(Icon::Wrench)
                .group(AdminNavGroup::Maintenance)
                .visible_for(VehicleMaintenanceJobPolicy::view_any),
        )
        .routes(|route| {
            route.get("/login", show_login);
            route.post("/login", login);
        });

    pages::register_billing_page(panel)
}
