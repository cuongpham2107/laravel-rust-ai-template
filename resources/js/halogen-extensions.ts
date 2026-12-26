import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('DispatchBoard', () => import('./pages/Admin/DispatchBoard'));
registerHalogenPage('TripStatistics', () => import('./pages/Admin/TripStatistics'));
