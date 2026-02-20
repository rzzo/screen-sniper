<svelte:options runes={true} />
<script lang="ts">
  import Trigger from '$comp/ui/dialog/trigger.svelte';

  let { child } = $props<{ child?: (ctx: { props: Record<string, unknown> }) => any }>();
</script>

<Trigger {child} />
