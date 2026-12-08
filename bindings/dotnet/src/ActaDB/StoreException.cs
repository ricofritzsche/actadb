namespace ActaDB;

/// <summary>The store could not read or write its storage file, or a record could not be encoded.</summary>
public sealed class StoreException(string message) : Exception(message);
