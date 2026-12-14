use std::sync::Arc;
use std::time::{Duration, SystemTime};

use gpui_kit::{App, AppContext as _, Context, Entity, Global, Task};

use crate::providers::router::Router;
use crate::report::{self, ReportData};
use crate::routes::Route;
use crate::services::Services;
use crate::services::error::ServiceError;
use crate::types::device::DeviceStatus;
use crate::types::disk::{CleanResult, CleanupKind, DiskReport};
use crate::types::performance::PerformanceSnapshot;
use crate::types::security::SecuritySettings;
use crate::types::system::SystemInfo;

const PERFORMANCE_INTERVAL: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoadState {
    #[default]
    Idle,
    Loading,
    Loaded,
    Failed,
}

#[derive(Debug)]
pub struct Resource<T> {
    pub value: Option<T>,
    pub load: LoadState,
    pub checked_at: Option<SystemTime>,
    pub error: Option<ServiceError>,
}

impl<T> Default for Resource<T> {
    fn default() -> Self {
        Self {
            value: None,
            load: LoadState::Idle,
            checked_at: None,
            error: None,
        }
    }
}

impl<T> Resource<T> {
    pub fn error_message(&self) -> Option<&'static str> {
        self.error.as_ref().map(ServiceError::user_message)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MutationState {
    #[default]
    Idle,
    Running,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NoticeKind {
    #[default]
    Progress,
    Success,
    Error,
}

#[derive(Clone, Debug)]
pub struct Notice {
    pub id: u64,
    pub message: String,
    pub kind: NoticeKind,
}

#[derive(Default)]
struct Revisions {
    system: u64,
    security: u64,
    disk: u64,
    performance: u64,
    devices: u64,
}

#[derive(Default)]
struct Tasks {
    system: Option<Task<()>>,
    security: Option<Task<()>>,
    disk: Option<Task<()>>,
    performance: Option<Task<()>>,
    performance_poll: Option<Task<()>>,
    devices: Option<Task<()>>,
    mutation: Option<Task<()>>,
}

pub struct AppState {
    services: Arc<Services>,
    pub system: Resource<SystemInfo>,
    pub security: Resource<SecuritySettings>,
    pub disk: Resource<DiskReport>,
    pub performance: Resource<PerformanceSnapshot>,
    pub devices: Resource<Vec<DeviceStatus>>,
    pub mutation: MutationState,
    pub notice: Option<Notice>,
    pub last_clean: Option<CleanResult>,
    performance_active: bool,
    notice_seq: u64,
    revisions: Revisions,
    tasks: Tasks,
}

pub struct GlobalAppState(pub Entity<AppState>);

impl Global for GlobalAppState {}

impl AppState {
    pub fn init(cx: &mut App) {
        let state = cx.new(|_| Self::new(Arc::new(Services::linux())));
        cx.set_global(GlobalAppState(state));
    }

    pub fn entity(cx: &App) -> Entity<Self> {
        cx.global::<GlobalAppState>().0.clone()
    }

    pub fn new(services: Arc<Services>) -> Self {
        Self {
            services,
            system: Resource::default(),
            security: Resource::default(),
            disk: Resource::default(),
            performance: Resource::default(),
            devices: Resource::default(),
            mutation: MutationState::Idle,
            notice: None,
            last_clean: None,
            performance_active: false,
            notice_seq: 0,
            revisions: Revisions::default(),
            tasks: Tasks::default(),
        }
    }

    pub fn is_loading(&self) -> bool {
        [
            self.system.load,
            self.security.load,
            self.disk.load,
            self.performance.load,
            self.devices.load,
        ]
        .contains(&LoadState::Loading)
    }

    pub fn refresh_all(&mut self, cx: &mut Context<Self>) {
        self.refresh_system(cx);
        self.refresh_security(cx);
        self.refresh_disk(cx);
        self.refresh_devices(cx);
        self.refresh_performance(cx);
    }

    pub fn refresh_system(&mut self, cx: &mut Context<Self>) {
        self.revisions.system = self.revisions.system.wrapping_add(1);
        let revision = self.revisions.system;
        self.system.load = LoadState::Loading;
        let service = self.services.system.clone();
        self.tasks.system = Some(cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { service.read() }).await;
            _ = this.update(cx, |state, cx| {
                if state.revisions.system != revision {
                    return;
                }
                apply_result(&mut state.system, result);
                cx.notify();
            });
        }));
    }

    pub fn refresh_security(&mut self, cx: &mut Context<Self>) {
        self.revisions.security = self.revisions.security.wrapping_add(1);
        let revision = self.revisions.security;
        self.security.load = LoadState::Loading;
        let service = self.services.security.clone();
        self.tasks.security = Some(cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { service.read() }).await;
            _ = this.update(cx, |state, cx| {
                if state.revisions.security != revision {
                    return;
                }
                apply_result(&mut state.security, result);
                cx.notify();
            });
        }));
    }

    pub fn refresh_disk(&mut self, cx: &mut Context<Self>) {
        self.revisions.disk = self.revisions.disk.wrapping_add(1);
        let revision = self.revisions.disk;
        self.disk.load = LoadState::Loading;
        let service = self.services.disk.clone();
        self.tasks.disk = Some(cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { service.read() }).await;
            _ = this.update(cx, |state, cx| {
                if state.revisions.disk != revision {
                    return;
                }
                apply_result(&mut state.disk, result);
                cx.notify();
            });
        }));
    }

    pub fn refresh_performance(&mut self, cx: &mut Context<Self>) {
        self.revisions.performance = self.revisions.performance.wrapping_add(1);
        let revision = self.revisions.performance;
        self.performance.load = LoadState::Loading;
        let service = self.services.performance.clone();
        self.tasks.performance = Some(cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { service.read() }).await;
            _ = this.update(cx, |state, cx| {
                if state.revisions.performance != revision {
                    return;
                }
                apply_result(&mut state.performance, result);
                cx.notify();
            });
        }));
    }

    pub fn refresh_devices(&mut self, cx: &mut Context<Self>) {
        self.revisions.devices = self.revisions.devices.wrapping_add(1);
        let revision = self.revisions.devices;
        self.devices.load = LoadState::Loading;
        let service = self.services.devices.clone();
        self.tasks.devices = Some(cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { service.read() }).await;
            _ = this.update(cx, |state, cx| {
                if state.revisions.devices != revision {
                    return;
                }
                apply_result(&mut state.devices, result);
                cx.notify();
            });
        }));
    }

    pub fn set_performance_active(&mut self, active: bool, cx: &mut Context<Self>) {
        if self.performance_active == active {
            return;
        }
        self.performance_active = active;

        if !active {
            self.tasks.performance_poll = None;
            return;
        }

        self.refresh_performance(cx);
        let service = self.services.performance.clone();
        self.tasks.performance_poll = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(PERFORMANCE_INTERVAL).await;
                let service = service.clone();
                let result = cx.background_spawn(async move { service.read() }).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if !state.performance_active {
                            return false;
                        }
                        apply_result(&mut state.performance, result);
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        }));
    }

    pub fn set_firewall(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if !self.begin_mutation("Mengubah pengaturan firewall", cx) {
            return;
        }
        let service = self.services.security.clone();
        self.tasks.mutation = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { service.set_firewall(enabled) })
                .await;
            _ = this.update(cx, |state, cx| {
                state.mutation = MutationState::Idle;
                match result {
                    Ok(()) => {
                        state.set_notice(
                            NoticeKind::Success,
                            if enabled {
                                "Firewall diaktifkan."
                            } else {
                                "Firewall dinonaktifkan."
                            },
                        );
                        state.refresh_security(cx);
                    }
                    Err(error) => {
                        state.set_notice(NoticeKind::Error, error.user_message());
                    }
                }
                cx.notify();
            });
        }));
    }

    pub fn set_auto_lock(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if !self.begin_mutation("Mengubah kunci layar", cx) {
            return;
        }
        let service = self.services.security.clone();
        self.tasks.mutation = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { service.set_auto_lock(enabled) })
                .await;
            _ = this.update(cx, |state, cx| {
                state.mutation = MutationState::Idle;
                match result {
                    Ok(()) => {
                        state.set_notice(
                            NoticeKind::Success,
                            if enabled {
                                "Kunci layar otomatis diaktifkan."
                            } else {
                                "Kunci layar otomatis dinonaktifkan."
                            },
                        );
                        state.refresh_security(cx);
                    }
                    Err(error) => {
                        state.set_notice(NoticeKind::Error, error.user_message());
                    }
                }
                cx.notify();
            });
        }));
    }

    pub fn clean_disk(&mut self, kinds: Vec<CleanupKind>, cx: &mut Context<Self>) {
        if kinds.is_empty() || !self.begin_mutation("Membersihkan disk", cx) {
            return;
        }
        let service = self.services.disk.clone();
        self.tasks.mutation = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { service.clean(&kinds) })
                .await;
            _ = this.update(cx, |state, cx| {
                state.mutation = MutationState::Idle;
                match result {
                    Ok(result) => {
                        let freed =
                            crate::format::size(crate::format::mebibytes(result.freed_bytes));
                        if result.failed.is_empty() {
                            state.set_notice(NoticeKind::Success, format!("{freed} dibebaskan."));
                        } else {
                            state.set_notice(
                                NoticeKind::Error,
                                format!(
                                    "{freed} dibebaskan. {} kategori gagal dibersihkan.",
                                    result.failed.len()
                                ),
                            );
                        }
                        state.last_clean = Some(result);
                        state.refresh_disk(cx);
                    }
                    Err(error) => {
                        state.set_notice(NoticeKind::Error, error.user_message());
                    }
                }
                cx.notify();
            });
        }));
    }

    pub fn test_audio(&mut self, cx: &mut Context<Self>) {
        if !self.begin_mutation("Menguji suara", cx) {
            return;
        }
        let service = self.services.devices.clone();
        self.tasks.mutation = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { service.test_audio() })
                .await;
            _ = this.update(cx, |state, cx| {
                state.mutation = MutationState::Idle;
                match result {
                    Ok(()) => {
                        state.set_notice(NoticeKind::Success, "Suara percobaan diputar.");
                    }
                    Err(error) => {
                        state.set_notice(NoticeKind::Error, error.user_message());
                    }
                }
                cx.notify();
            });
        }));
    }

    pub fn recheck_printer(&mut self, cx: &mut Context<Self>) {
        if !self.begin_mutation("Memeriksa printer", cx) {
            return;
        }
        let service = self.services.devices.clone();
        self.tasks.mutation = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { service.recheck_printer() })
                .await;
            _ = this.update(cx, |state, cx| {
                state.mutation = MutationState::Idle;
                match result {
                    Ok(printer) => {
                        if let Some(devices) = &mut state.devices.value
                            && let Some(existing) = devices
                                .iter_mut()
                                .find(|device| device.kind == printer.kind)
                        {
                            *existing = printer;
                        }
                        state.set_notice(NoticeKind::Success, "Pemeriksaan printer selesai.");
                    }
                    Err(error) => {
                        state.set_notice(NoticeKind::Error, error.user_message());
                    }
                }
                cx.notify();
            });
        }));
    }

    pub fn report_data(&self) -> Option<ReportData> {
        Some(ReportData {
            system: self.system.value.clone()?,
            security: self.security.value,
            disk: self.disk.value.clone(),
            performance: self.performance.value.clone(),
            devices: self.devices.value.clone(),
            generated_at: SystemTime::now(),
        })
    }

    pub fn report_text(&self) -> Option<String> {
        self.report_data()
            .map(|data| report::build(&data, self.last_clean.as_ref()))
    }

    pub fn route_changed(&mut self, cx: &mut Context<Self>) {
        let active = Router::entity(cx).read(cx).route() == Route::Performance;
        self.set_performance_active(active, cx);
    }

    fn set_notice(&mut self, kind: NoticeKind, message: impl Into<String>) {
        self.notice_seq = self.notice_seq.wrapping_add(1);
        self.notice = Some(Notice {
            id: self.notice_seq,
            message: message.into(),
            kind,
        });
    }

    fn begin_mutation(&mut self, label: &str, cx: &mut Context<Self>) -> bool {
        if self.mutation == MutationState::Running {
            self.set_notice(NoticeKind::Error, ServiceError::MutationBusy.user_message());
            cx.notify();
            return false;
        }
        self.mutation = MutationState::Running;
        self.set_notice(NoticeKind::Progress, label);
        cx.notify();
        true
    }
}

fn apply_result<T>(resource: &mut Resource<T>, result: Result<T, ServiceError>) {
    match result {
        Ok(value) => {
            resource.value = Some(value);
            resource.load = LoadState::Loaded;
            resource.checked_at = Some(SystemTime::now());
            resource.error = None;
        }
        Err(error) => {
            resource.load = LoadState::Failed;
            resource.error = Some(error);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LoadState, Resource, apply_result};
    use crate::services::error::ServiceError;

    #[test]
    fn failure_keeps_previous_value() {
        let mut resource = Resource {
            value: Some(1_u32),
            load: LoadState::Loaded,
            checked_at: None,
            error: None,
        };

        apply_result(&mut resource, Err(ServiceError::MutationBusy));

        assert_eq!(resource.value, Some(1));
        assert_eq!(resource.load, LoadState::Failed);
        assert!(resource.error_message().is_some());
    }
}
