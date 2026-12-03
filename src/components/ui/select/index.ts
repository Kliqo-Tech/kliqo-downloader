export { default as Select } from "./Select.vue";
export interface SelectOption {
  value: string;
  label: string;
  description?: string;
  disabled?: boolean;
}
