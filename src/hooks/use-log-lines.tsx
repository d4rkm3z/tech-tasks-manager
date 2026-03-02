import {useSyncExternalStore} from "react";

let listeners: Set<() => void> = new Set();
let lines: any[] = [];

const MAX_LINES = 5000;

export const logStore = {
    append(line: string) {
        lines.push(line);

        if (lines.length > MAX_LINES) {
            lines = lines.slice(lines.length - MAX_LINES);
        }

        emit();
    },

    clear() {
        lines = [];
        emit();
    },

    // для React
    subscribe(callback: () => void) {
        listeners.add(callback);
        return () => listeners.delete(callback);
    },

    getSnapshot() {
        return lines;
    }
};

function emit() {
    for (const listener of listeners) listener();
}

export function useLogLines() {
    return useSyncExternalStore(
        logStore.subscribe,
        logStore.getSnapshot
    );
}