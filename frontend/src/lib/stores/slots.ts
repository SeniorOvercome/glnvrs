// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
import { writable } from 'svelte/store';
import type { MonthlyHaltStatus } from '$api/robson';

export const haltStatus = writable<MonthlyHaltStatus | null>(null);
