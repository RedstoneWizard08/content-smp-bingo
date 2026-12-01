<script lang="ts">
    import "../app.pcss";
    import { initClient } from "#lib/socket";
    import { onMount } from "svelte";
    import { page } from "$app/state";
    const { children } = $props();

    onMount(() => {
        initClient(page.url);
    });
</script>

{@render children()}
