<script setup>
import { computed, reactive } from "vue";

const props = defineProps({
    action: { type: String, required: true },
    method: { type: String, default: "POST" },
    cancelUrl: { type: String, default: "" },
    csrfToken: { type: String, required: true },
    fields: { type: Array, required: true },
    record: { type: Object, default: null },
    combos: { type: Object, default: () => ({}) },
    errors: { type: Object, default: () => ({}) },
    labels: { type: Object, default: () => ({}) },
});

const pad = (number) => String(number).padStart(2, "0");

// Dates are stored in UTC and shown in the browser's time zone; __tz__ tells the server how to go back.
function toLocal(value) {
    if (!value) return "";
    const date = new Date(`${String(value).replace(" ", "T")}Z`);
    if (Number.isNaN(date.getTime())) return value;
    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}`;
}

function initial(field) {
    const stored = props.record ? props.record[field.field] : undefined;
    if (field.type === "multi") return (stored ?? []).map(String);
    if (field.type === "bool") return Boolean(Number(stored ?? field.default));
    if (field.type === "datetime" && field.utc && stored) return toLocal(stored);
    if (field.type === "datetime" && stored) return String(stored).replace(" ", "T");
    if (field.type === "password") return "";
    return stored ?? field.default ?? "";
}

const values = reactive(Object.fromEntries(props.fields.map((field) => [field.field, initial(field)])));
const timezone = computed(() => -new Date().getTimezoneOffset() / 60);
const spoofed = computed(() => props.method.toUpperCase() !== "POST");
const options = (field) => props.combos[field.field] ?? field.options ?? [];
const problems = (field) => props.errors[field.field] ?? [];
const inputType = (field) =>
    ({ numeric: "number", date: "date", datetime: "datetime-local", time: "time", password: "password", url: "url" })[field.type] ?? "text";
const unsupported = (field) => ["file", "image", "securefile"].includes(field.type);
const separate = (value) => (value === "" ? "" : value.replace("T", " "));
</script>

<template>
    <form :action="action" method="POST" class="card">
        <div class="card-body">
            <input type="hidden" name="_token" :value="csrfToken">
            <input v-if="spoofed" type="hidden" name="_method" :value="method">
            <input type="hidden" name="__tz__" :value="timezone">

            <div class="row">
                <div v-for="field in fields" :key="field.field" :class="field.class || 'col-md-6'">
                    <div class="mb-3">
                        <label :for="field.field" class="form-label">{{ field.name }}</label>

                        <template v-if="unsupported(field)">
                            <p class="form-text">{{ field.name }}</p>
                        </template>

                        <template v-else-if="field.type === 'bool'">
                            <div class="form-check">
                                <input type="hidden" :name="field.field" value="0">
                                <input :id="field.field" v-model="values[field.field]" type="checkbox" class="form-check-input"
                                    :name="field.field" value="1" :disabled="field.readonly">
                            </div>
                        </template>

                        <template v-else-if="field.type === 'textarea' || field.type === 'summernote'">
                            <textarea :id="field.field" v-model="values[field.field]" :name="field.field" rows="4" :disabled="field.readonly"
                                class="form-control" :class="{ 'is-invalid': problems(field).length }"></textarea>
                        </template>

                        <template v-else-if="field.type === 'combobox' || field.type === 'enum'">
                            <select :id="field.field" v-model="values[field.field]" :name="field.field" class="form-select" :disabled="field.readonly"
                                :class="{ 'is-invalid': problems(field).length }">
                                <option value=""></option>
                                <option v-for="[key, label] in options(field)" :key="key" :value="key">{{ label }}</option>
                            </select>
                        </template>

                        <template v-else-if="field.type === 'multi'">
                            <select :id="field.field" v-model="values[field.field]" multiple class="form-select" :disabled="field.readonly"
                                :class="{ 'is-invalid': problems(field).length }">
                                <option v-for="[key, label] in options(field)" :key="key" :value="key">{{ label }}</option>
                            </select>
                            <!-- An empty selection posts an empty value: that is how a form detaches every row. -->
                            <input v-if="!values[field.field].length" type="hidden" :name="field.field" value="">
                            <input v-for="key in values[field.field]" :key="key" type="hidden" :name="field.field + '[]'"
                                :value="key">
                        </template>

                        <template v-else-if="field.type === 'datetime'">
                            <input :id="field.field" v-model="values[field.field]" type="datetime-local" step="1" :disabled="field.readonly"
                                class="form-control" :class="{ 'is-invalid': problems(field).length }">
                            <input type="hidden" :name="field.field" :value="separate(values[field.field])">
                        </template>

                        <template v-else>
                            <input :id="field.field" v-model="values[field.field]" :type="inputType(field)" :name="field.field"
                                :step="field.type === 'numeric' ? 'any' : undefined" :disabled="field.readonly" class="form-control"
                                :class="{ 'is-invalid': problems(field).length }">
                        </template>

                        <div v-for="message in problems(field)" :key="message" class="invalid-feedback d-block">{{ message }}</div>
                    </div>
                </div>
            </div>
        </div>
        <div class="card-footer d-flex gap-2">
            <button type="submit" class="btn btn-primary">{{ labels.guardar }}</button>
            <a v-if="cancelUrl" :href="cancelUrl" class="btn btn-outline-secondary">{{ labels.cancelar }}</a>
        </div>
    </form>
</template>
