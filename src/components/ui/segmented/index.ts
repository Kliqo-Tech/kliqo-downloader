export { default as Segmented } from "./Segmented.vue";
export interface SegmentedOption<T extends string = string> {
  value: T;
  label: string;
}
