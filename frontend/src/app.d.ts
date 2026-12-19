// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
declare global {
  namespace App {
    interface Locals {
      session?: {
        authenticated: boolean;
      };
    }
    interface PageData {
      session?: App.Locals['session'];
    }
  }
}

export {};
