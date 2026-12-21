/// <reference types="vite/client" />

declare module "virtual:chapters" {
  const chapters: import("./content").Chapter[];
  export default chapters;
}
declare module "virtual:reports" {
  const reports: import("./content").Reports;
  export default reports;
}
