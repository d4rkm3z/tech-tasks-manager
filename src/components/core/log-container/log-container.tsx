import {Textarea} from "@/components/ui/textarea.tsx";
import {useEffect, useRef} from "react";
import {useLogLines} from "@/hooks/use-log-lines.tsx";

import styles from './log-container.module.css';

export const LogContainer = () => {
    const lines = useLogLines();
    const ref = useRef<any>(null);

    const text = lines.join("\n");

    useEffect(() => {
        const el = ref?.current;
        if (!el) return;

        el.scrollTop = el.scrollHeight;
    }, [text]);

    return (
        <div className={styles.root}>
            <Textarea className={styles.logContainer}
                      ref={ref}
                      readOnly={true}
                      rows={15}
                      value={text}
            />
        </div>
    )
}
