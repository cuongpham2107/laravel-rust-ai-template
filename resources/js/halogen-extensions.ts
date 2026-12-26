import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('TripStatistics', () => import('./pages/Admin/TripStatistics'));
