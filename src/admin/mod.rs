pub mod db_errors;
pub mod pages;
pub mod resources;
pub mod widgets;

use halogen::csp::Directive;
use halogen::custom::CustomPage;
use halogen::i18n::Label;
use halogen::schema::{Autocomplete, Checkbox, Component, FieldBase, Form, TextInput, TextInputType};
use halogen::widgets::Widgets;
use halogen::{Admin, Colors, Dashboard, Density, Icon, NavigationGroup, NavigationItem, Panel, PanelPage, Width};
use halogen_permissions::Permissions;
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
use crate::models::{AdminPolicy, User};

use self::pages::VehicleDispatchBoard;
pub use self::pages::{DashboardPeriodFilter, DashboardPeriodPreset};
use self::resources::{
    DriverShiftResource, OrderResource, OvertimeRegistrationResource, StaffAccountResource, TripResource,
    VehicleMaintenanceJobResource, register_master_and_pricing,
};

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
    #[label("Bảo dưỡng")]
    Maintenance,
    #[label("Hoạt động")]
    Activities,
    #[label("Cấu hình")]
    Configuration,
}

pub struct AdminDashboard;

impl PanelPage for AdminDashboard {
    type User = User;
    const SLUG: &'static str = "";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::LayoutDashboard);
    const NAVIGATION_SORT: Option<i32> = Some(0);
    const SHOULD_REGISTER_NAVIGATION: bool = true;

    fn title() -> Label {
        "Bảng điều hành Vận tải".into()
    }

    fn navigation_label() -> Label {
        "Bảng điều hành Vận tải".into()
    }

    fn navigation_group() -> Option<Label> {
        Some(AdminNavGroup::Overview.into())
    }
}

impl Dashboard for AdminDashboard {
    type Filters = pages::dashboard::DashboardPeriodFilter;

    fn filters(form: halogen::form::Form<Self::Filters>) -> halogen::form::Form<Self::Filters> {
        pages::dashboard::filters(form)
    }

    fn widgets(widgets: Widgets<User, Self::Filters>) -> Widgets<User, Self::Filters> {
        pages::dashboard::widgets(widgets)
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
        .brand_name("TMS - ASGT")
        .brand_logo("/images/ASG.png")
        .brand_logo_height("2rem")
        .colors(Colors::new().primary("#008fd5"))
        .theme("/halogen-theme/theme.css")
        .max_content_width(Width::Full)
        .density(Density::Compact)
        .locale("vi")
        .timezone("Asia/Ho_Chi_Minh")
        .database_transactions()
        .without_login()
        .content_security_policy(
            Directive::ImgSrc,
            [
                "https://*.tile.openstreetmap.org",
                "https://mt0.google.com",
                "https://mt1.google.com",
                "https://mt2.google.com",
                "https://mt3.google.com",
            ],
        )
        .auth_middleware(reject_out_of_range_ids)
        .dashboard::<AdminDashboard>()
        .navigation_groups([
            NavigationGroup::new(AdminNavGroup::Overview),
            NavigationGroup::new(AdminNavGroup::Operations),
            NavigationGroup::new(AdminNavGroup::FreightAndBilling),
            NavigationGroup::new(AdminNavGroup::Management),
            NavigationGroup::new(AdminNavGroup::Maintenance),
            NavigationGroup::new(AdminNavGroup::Activities),
            NavigationGroup::new(AdminNavGroup::Configuration),
        ])
        .plugin_with(
            Permissions::new()
                .super_admin("super_admin")
                .navigation_group(AdminNavGroup::Configuration),
        )
        .resource::<StaffAccountResource>()
        .resource::<OrderResource>()
        .resource::<TripResource>()
        .resource::<DriverShiftResource>()
        .resource::<OvertimeRegistrationResource>()
        .resource::<VehicleMaintenanceJobResource>()
        .custom_page::<VehicleDispatchBoard>()
        .asset_module(
            halogen::AssetModule::new(React, "/halogen-extensions/extensions.js")
                .components(["ChartWidget"])
                .pages([
                    pages::dispatch_board::VehicleDispatchBoard::COMPONENT,
                    pages::TripStatisticsReport::COMPONENT,
                    "Admin/DriverDutyReport",
                    "Admin/DriverMonthlyKmReport",
                    "Admin/DriverShiftCalendar",
                    "Admin/DriverTimesheetReport",
                    "Admin/GoogleMapTracking",
                    "Admin/TripTimeline",
                    "Admin/VehicleKmCycleReport",
                    "Admin/VehicleKmReport",
                ]),
        )
        .authenticated_routes(|route| {
            route.get("/orders/export", resources::export_orders_excel_route);
            route.get("/trips/export", resources::export_trips_excel_route);
            route.get("/trips/{trip}/timeline", pages::trip_timeline::show);
        });
    let panel = register_master_and_pricing(panel);
    let panel = panel
        .navigation_item(
            NavigationItem::new("Bảng điều hành Vận tải")
                .url("/admin")
                .icon(Icon::LayoutDashboard)
                .group(AdminNavGroup::Overview)
                .sort(0)
                .visible_for(AdminPolicy::view_dashboard),
        )
        .navigation_item(
            NavigationItem::new("Theo dõi thực tế")
                .url("/admin/google-map-tracking")
                .icon(Icon::Globe)
                .group(AdminNavGroup::Overview)
                .sort(3)
                .visible_for(AdminPolicy::view_google_map),
        )
        .routes(|route| {
            route.get("/login", show_login);
            route.post("/login", login);
        });
    let panel = pages::register_billing_page(panel);
    pages::reports::register_dashboard_reports_and_maps(panel)
}
