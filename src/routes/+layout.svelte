<script lang="ts">
    import "../app.css";
    import { initClient } from "$lib/socket";
    const { children } = $props();

    initClient();
</script>

{@render children()}
