import {useEffect} from "react";
import {invoke} from "@tauri-apps/api/core";
import {attachLogger, LogLevel} from '@tauri-apps/plugin-log';
import {LogContainer} from './components/core/log-container'
import {Button} from "@/components/ui/button.tsx";
import {logStore} from "@/hooks/use-log-lines.tsx";

import styles from "./App.module.css";

const logCb = ({level, message}: { level: LogLevel, message: string }) => {
    if (level.valueOf() <= 1) return;

    logStore.append(`LEVEL: ${level.valueOf()} | ${message}`);
}

function App() {
    useEffect(() => {
        (async () => {
            await attachLogger(logCb);
        })();
    }, []);

    return (
        <main>
            <div className={styles.container}>

                <Button onClick={async () => console.log(await invoke("load_data"))}>Click me</Button>

                <LogContainer />
            </div>
        </main>
    );
}

export default App;
