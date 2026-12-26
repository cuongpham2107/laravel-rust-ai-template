import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('DispatchBoard', () => import('./pages/Admin/DispatchBoard'));
registerHalogenPage('TripStatistics', () => import('./pages/Admin/TripStatistics'));
registerHalogenPage('Admin/DriverDutyReport', () => import('./pages/Admin/DriverDutyReport'));
registerHalogenPage('Admin/DriverMonthlyKmReport', () => import('./pages/Admin/DriverMonthlyKmReport'));
registerHalogenPage('Admin/DriverShiftCalendar', () => import('./pages/Admin/DriverShiftCalendar'));
registerHalogenPage('Admin/DriverTimesheetReport', () => import('./pages/Admin/DriverTimesheetReport'));
registerHalogenPage('Admin/GoogleMapTracking', () => import('./pages/Admin/GoogleMapTracking'));
registerHalogenPage('Admin/TripTimeline', () => import('./pages/Admin/TripTimeline'));
registerHalogenPage('Admin/VehicleKmCycleReport', () => import('./pages/Admin/VehicleKmCycleReport'));
registerHalogenPage('Admin/VehicleKmReport', () => import('./pages/Admin/VehicleKmReport'));
