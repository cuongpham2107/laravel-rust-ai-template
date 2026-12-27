import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('DispatchBoard', () => import('./pages/Admin/DispatchBoard'));
registerHalogenPage('TripStatistics', () => import('./pages/Admin/TripStatistics'));
registerHalogenPage('Admin/DriverShiftCalendar', () => import('./pages/Admin/DriverShiftCalendar'));
registerHalogenPage('Admin/DriverTimesheetReport', () => import('./pages/Admin/DriverTimesheetReport'));
registerHalogenPage('Admin/GoogleMapTracking', () => import('./pages/Admin/GoogleMapTracking'));
