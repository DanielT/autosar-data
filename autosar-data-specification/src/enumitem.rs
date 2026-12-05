use crate::hashfunc;

#[derive(Debug)]
/// The error type `ParseEnumItemError` is returned when `from_str()` / `parse()` fails for `EnumItem`
pub struct ParseEnumItemError;

#[allow(dead_code, non_camel_case_types)]
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
#[repr(u16)]
#[non_exhaustive]
#[rustfmt::skip]
/// Enum of all possible enum values in Autosar
pub enum EnumItem {
    /// -500-MILES
    _500Miles                                                              = 94,
    /// 1
    _1                                                                     = 876,
    /// 1-0
    _1_0                                                                   = 2511,
    /// 1-001
    _1_001                                                                 = 872,
    /// 1-1-001
    _1_1_001                                                               = 1055,
    /// 1-8
    _1_8                                                                   = 922,
    /// 10
    _10                                                                    = 1551,
    /// 100
    _100                                                                   = 2788,
    /// 10000BASE-T1
    _10000baseT1                                                           = 1828,
    /// 1000BASE-T
    _1000baseT                                                             = 2893,
    /// 1000BASE-T1
    _1000baseT1                                                            = 314,
    /// 100BASE-T1
    _100baseT1                                                             = 2179,
    /// 100BASE-TX
    _100baseTx                                                             = 1796,
    /// 10BASE-T1S
    _10baseT1s                                                             = 618,
    /// 12
    _12                                                                    = 2398,
    /// 120
    _120                                                                   = 1069,
    /// 15
    _15                                                                    = 1424,
    /// 150
    _150                                                                   = 1639,
    /// 16
    _16                                                                    = 199,
    /// 16-KHZ
    _16Khz                                                                 = 742,
    /// 176-4-KHZ
    _176_4Khz                                                              = 784,
    /// 192-KHZ
    _192Khz                                                                = 2445,
    /// 2
    _2                                                                     = 432,
    /// 20
    _20                                                                    = 1566,
    /// 200
    _200                                                                   = 2417,
    /// 24
    _24                                                                    = 1328,
    /// 24-25
    _24_25                                                                 = 1823,
    /// 24-KHZ
    _24Khz                                                                 = 245,
    /// 240
    _240                                                                   = 2843,
    /// 25
    _25                                                                    = 177,
    /// 25-24
    _25_24                                                                 = 1720,
    /// 2500BASE-T1
    _2500baseT1                                                            = 2800,
    /// 30
    _30                                                                    = 2553,
    /// 300
    _300                                                                   = 1428,
    /// 32-KHZ
    _32Khz                                                                 = 971,
    /// 4-1-1
    _4_1_1                                                                 = 869,
    /// 4-2-0
    _4_2_0                                                                 = 8,
    /// 4-2-2
    _4_2_2                                                                 = 316,
    /// 4-2-2-4
    _4_2_2_4                                                               = 1526,
    /// 4-4-4
    _4_4_4                                                                 = 251,
    /// 4-4-4-4
    _4_4_4_4                                                               = 873,
    /// 44-1-KHZ
    _44_1Khz                                                               = 2187,
    /// 48
    _48                                                                    = 1907,
    /// 48-KHZ
    _48Khz                                                                 = 597,
    /// 5
    _5                                                                     = 1118,
    /// 50
    _50                                                                    = 704,
    /// 5000BASE-T1
    _5000baseT1                                                            = 1087,
    /// 60
    _60                                                                    = 1522,
    /// 72
    _72                                                                    = 2386,
    /// 8
    _8                                                                     = 1256,
    /// 8-KHZ
    _8Khz                                                                  = 2545,
    /// 85
    _85                                                                    = 1578,
    /// 88-2-KHZ
    _88_2Khz                                                               = 2451,
    /// 96-KHZ
    _96Khz                                                                 = 2779,
    /// AA
    Aa                                                                     = 1376,
    /// AB
    Ab                                                                     = 166,
    /// ABSTRACT
    Abstract                                                               = 2804,
    /// ABSTRACT-ACCESS-POINT
    AbstractAccessPoint                                                    = 261,
    /// ABSTRACT-CAN-CLUSTER
    AbstractCanCluster                                                     = 2667,
    /// ABSTRACT-CAN-COMMUNICATION-CONNECTOR
    AbstractCanCommunicationConnector                                      = 2799,
    /// ABSTRACT-CAN-COMMUNICATION-CONTROLLER
    AbstractCanCommunicationController                                     = 1799,
    /// ABSTRACT-CAN-PHYSICAL-CHANNEL
    AbstractCanPhysicalChannel                                             = 2110,
    /// ABSTRACT-CLASS-TAILORING
    AbstractClassTailoring                                                 = 1421,
    /// ABSTRACT-CRYPTO-KEY-SLOT-INTERFACE
    AbstractCryptoKeySlotInterface                                         = 442,
    /// ABSTRACT-CRYPTO-KEY-SLOT-TO-PORT-PROTOTYPE-MAPPING
    AbstractCryptoKeySlotToPortPrototypeMapping                            = 302,
    /// ABSTRACT-DO-IP-LOGIC-ADDRESS-PROPS
    AbstractDoIpLogicAddressProps                                          = 2524,
    /// ABSTRACT-DO-IP-PORT-MAPPING
    AbstractDoIpPortMapping                                                = 2335,
    /// ABSTRACT-ETHERNET-FRAME
    AbstractEthernetFrame                                                  = 1367,
    /// ABSTRACT-EVENT
    AbstractEvent                                                          = 1062,
    /// ABSTRACT-EXECUTION-CONTEXT
    AbstractExecutionContext                                               = 1701,
    /// ABSTRACT-FUNCTIONAL-CLUSTER-DESIGN
    AbstractFunctionalClusterDesign                                        = 179,
    /// ABSTRACT-IAM-REMOTE-SUBJECT
    AbstractIamRemoteSubject                                               = 2038,
    /// ABSTRACT-IMPLEMENTATION-DATA-TYPE
    AbstractImplementationDataType                                         = 1296,
    /// ABSTRACT-IMPLEMENTATION-DATA-TYPE-ELEMENT
    AbstractImplementationDataTypeElement                                  = 794,
    /// ABSTRACT-MAC-SEC-COMMUNICATION
    AbstractMacSecCommunication                                            = 388,
    /// ABSTRACT-MESSAGE-TO-SECURE-CHANNEL-MAPPING
    AbstractMessageToSecureChannelMapping                                  = 368,
    /// ABSTRACT-PROCESS-ATTRIBUTE
    AbstractProcessAttribute                                               = 2907,
    /// ABSTRACT-PROVIDED-PORT-PROTOTYPE
    AbstractProvidedPortPrototype                                          = 901,
    /// ABSTRACT-RAW-DATA-STREAM-INTERFACE
    AbstractRawDataStreamInterface                                         = 1508,
    /// ABSTRACT-REQUIRED-PORT-PROTOTYPE
    AbstractRequiredPortPrototype                                          = 840,
    /// ABSTRACT-SECURITY-EVENT-FILTER
    AbstractSecurityEventFilter                                            = 2805,
    /// ABSTRACT-SECURITY-IDSM-INSTANCE-FILTER
    AbstractSecurityIdsmInstanceFilter                                     = 1172,
    /// ABSTRACT-SERVICE-INSTANCE
    AbstractServiceInstance                                                = 277,
    /// ABSTRACT-SIGNAL-BASED-TO-I-SIGNAL-TRIGGERING-MAPPING
    AbstractSignalBasedToISignalTriggeringMapping                          = 1337,
    /// ABSTRACT-SUSPEND-TO-RAM-INTERFACE
    AbstractSuspendToRamInterface                                          = 2180,
    /// ABSTRACT-SUSPEND-TO-RAM-MAPPING
    AbstractSuspendToRamMapping                                            = 2585,
    /// ABSTRACT-SYNCHRONIZED-TIME-BASE-INTERFACE
    AbstractSynchronizedTimeBaseInterface                                  = 2692,
    /// ACCEPT-ALL
    AcceptAll                                                              = 254,
    /// ACCEPT-CONFIGURED
    AcceptConfigured                                                       = 391,
    /// ACCES-PERRMISSION-SERVICE-CLASS
    AccesPerrmissionServiceClass                                           = 1792,
    /// ACCESS-PERMISSION-INSTANCE-OVERRIDES-CLASS
    AccessPermissionInstanceOverridesClass                                 = 535,
    /// ACCESS-PERMISSION-SERVICE-CLASS
    AccessPermissionServiceClass                                           = 1275,
    /// ACCESS-PERMISSION-SERVICE-INSTANCE
    AccessPermissionServiceInstance                                        = 2294,
    /// ACK-WITH-RT
    AckWithRt                                                              = 444,
    /// ACK-WITHOUT-RT
    AckWithoutRt                                                           = 286,
    /// ACL-OBJECT-SET
    AclObjectSet                                                           = 1667,
    /// ACL-OPERATION
    AclOperation                                                           = 410,
    /// ACL-PERMISSION
    AclPermission                                                          = 1772,
    /// ACL-ROLE
    AclRole                                                                = 1934,
    /// ACTION
    Action                                                                 = 1960,
    /// ACTION-ITEM
    ActionItem                                                             = 2737,
    /// ACTION-LIST
    ActionList                                                             = 926,
    /// ACTIVATE
    Activate                                                               = 610,
    /// ACTIVATION-AND-TRIGGER-UNICAST
    ActivationAndTriggerUnicast                                            = 2140,
    /// ACTIVATION-MULTICAST
    ActivationMulticast                                                    = 1042,
    /// ACTIVATION-UNICAST
    ActivationUnicast                                                      = 2729,
    /// ACTIVATION-UNICAST-AND-MULTICAST
    ActivationUnicastAndMulticast                                          = 2922,
    /// ACTIVE
    Active                                                                 = 503,
    /// ADAPTIVE-APPLICATION-SW-COMPONENT-TYPE
    AdaptiveApplicationSwComponentType                                     = 2031,
    /// ADAPTIVE-AUTOSAR-APPLICATION
    AdaptiveAutosarApplication                                             = 331,
    /// ADAPTIVE-EVENT-RECEIVED
    AdaptiveEventReceived                                                  = 54,
    /// ADAPTIVE-EVENT-SENT
    AdaptiveEventSent                                                      = 2648,
    /// ADAPTIVE-FIELD-GETTER-CALLED
    AdaptiveFieldGetterCalled                                              = 506,
    /// ADAPTIVE-FIELD-GETTER-COMPLETED
    AdaptiveFieldGetterCompleted                                           = 1301,
    /// ADAPTIVE-FIELD-NOTIFICATION-RECEIVED
    AdaptiveFieldNotificationReceived                                      = 994,
    /// ADAPTIVE-FIELD-NOTIFICATION-SENT
    AdaptiveFieldNotificationSent                                          = 2188,
    /// ADAPTIVE-FIELD-SETTER-CALLED
    AdaptiveFieldSetterCalled                                              = 934,
    /// ADAPTIVE-FIELD-SETTER-COMPLETED
    AdaptiveFieldSetterCompleted                                           = 1665,
    /// ADAPTIVE-FIREWALL-MODULE-INSTANTIATION
    AdaptiveFirewallModuleInstantiation                                    = 1495,
    /// ADAPTIVE-FIREWALL-TO-PORT-PROTOTYPE-MAPPING
    AdaptiveFirewallToPortPrototypeMapping                                 = 882,
    /// ADAPTIVE-METHOD-CALL-RECEIVED
    AdaptiveMethodCallReceived                                             = 893,
    /// ADAPTIVE-METHOD-CALLED
    AdaptiveMethodCalled                                                   = 2627,
    /// ADAPTIVE-METHOD-RESPONSE-RECEIVED
    AdaptiveMethodResponseReceived                                         = 2146,
    /// ADAPTIVE-METHOD-RESPONSE-SENT
    AdaptiveMethodResponseSent                                             = 1417,
    /// ADAPTIVE-MODULE-INSTANTIATION
    AdaptiveModuleInstantiation                                            = 396,
    /// ADAPTIVE-PLATFORM-SERVICE-INSTANCE
    AdaptivePlatformServiceInstance                                        = 1075,
    /// ADAPTIVE-SERVICE-FIND-COMPLETED
    AdaptiveServiceFindCompleted                                           = 115,
    /// ADAPTIVE-SERVICE-FIND-STARTED
    AdaptiveServiceFindStarted                                             = 401,
    /// ADAPTIVE-SERVICE-OFFER-COMPLETED
    AdaptiveServiceOfferCompleted                                          = 2060,
    /// ADAPTIVE-SERVICE-OFFER-STARTED
    AdaptiveServiceOfferStarted                                            = 1086,
    /// ADAPTIVE-SERVICE-STOP-SUBSCRIPTION-COMPLETED
    AdaptiveServiceStopSubscriptionCompleted                               = 25,
    /// ADAPTIVE-SERVICE-STOP-SUBSCRIPTION-STARTED
    AdaptiveServiceStopSubscriptionStarted                                 = 2685,
    /// ADAPTIVE-SERVICE-SUBSCRIPTION-ACKNOWLEDGE-COMPLETED
    AdaptiveServiceSubscriptionAcknowledgeCompleted                        = 1032,
    /// ADAPTIVE-SERVICE-SUBSCRIPTION-ACKNOWLEDGE-STARTED
    AdaptiveServiceSubscriptionAcknowledgeStarted                          = 320,
    /// ADAPTIVE-SERVICE-SUBSCRIPTION-COMPLETED
    AdaptiveServiceSubscriptionCompleted                                   = 1886,
    /// ADAPTIVE-SERVICE-SUBSCRIPTION-STARTED
    AdaptiveServiceSubscriptionStarted                                     = 685,
    /// ADAPTIVE-SWC-INTERNAL-BEHAVIOR
    AdaptiveSwcInternalBehavior                                            = 2231,
    /// ADDR-METHOD-SHORT-NAME
    AddrMethodShortName                                                    = 2114,
    /// ADDR-METHOD-SHORT-NAME-AND-ALIGNMENT
    AddrMethodShortNameAndAlignment                                        = 862,
    /// AES-3-32-BIT
    Aes3_32Bit                                                             = 1474,
    /// AF
    Af                                                                     = 1349,
    /// AFTER-SALES
    AfterSales                                                             = 2533,
    /// AFTERMAKET
    Aftermaket                                                             = 2259,
    /// AFTERMARKET
    Aftermarket                                                            = 1014,
    /// AGE
    Age                                                                    = 822,
    /// AGE-CONSTRAINT
    AgeConstraint                                                          = 2204,
    /// AGGREGATION-TAILORING
    AggregationTailoring                                                   = 2350,
    /// AGREED
    Agreed                                                                 = 157,
    /// AH
    Ah                                                                     = 1649,
    /// ALIAS-NAME-SET
    AliasNameSet                                                           = 1975,
    /// ALIVE-SUPERVISION
    AliveSupervision                                                       = 964,
    /// ALL
    All                                                                    = 1324,
    /// ALL-16-BIT
    All16Bit                                                               = 1615,
    /// ALL-INDICES-DIFFERENT-ARRAY-SIZE
    AllIndicesDifferentArraySize                                           = 1058,
    /// ALL-INDICES-SAME-ARRAY-SIZE
    AllIndicesSameArraySize                                                = 71,
    /// ALL-PARTIAL-NETWORKS-ACTIVE
    AllPartialNetworksActive                                               = 362,
    /// ALL-SUPPORTED-DTCS
    AllSupportedDtcs                                                       = 478,
    /// ALLOCATOR
    Allocator                                                              = 1809,
    /// ALLOW
    Allow                                                                  = 469,
    /// ALTERNATING-8-BIT
    Alternating8Bit                                                        = 190,
    /// ALWAYS
    Always                                                                 = 744,
    /// ALWAYS-ENFORCE-TLS-CONNECTION
    AlwaysEnforceTlsConnection                                             = 1842,
    /// AM
    Am                                                                     = 2789,
    /// AMBER-WARNING
    AmberWarning                                                           = 712,
    /// ANALYZED-EXECUTION-TIME
    AnalyzedExecutionTime                                                  = 288,
    /// AND
    And                                                                    = 645,
    /// ANY
    Any                                                                    = 499,
    /// ANY-PARTIAL-NETWORK-ACTIVE
    AnyPartialNetworkActive                                                = 925,
    /// ANY-SEND-OPERATION
    AnySendOperation                                                       = 1814,
    /// ANY-STANDARDIZED
    AnyStandardized                                                        = 2726,
    /// AP
    Ap                                                                     = 746,
    /// AP-APPLICATION-ENDPOINT
    ApApplicationEndpoint                                                  = 541,
    /// AP-APPLICATION-ERROR
    ApApplicationError                                                     = 2135,
    /// AP-APPLICATION-ERROR-DOMAIN
    ApApplicationErrorDomain                                               = 139,
    /// AP-APPLICATION-ERROR-SET
    ApApplicationErrorSet                                                  = 1564,
    /// AP-SOMEIP-TRANSFORMATION-PROPS
    ApSomeipTransformationProps                                            = 385,
    /// API
    Api                                                                    = 127,
    /// API-BASED
    ApiBased                                                               = 1371,
    /// API-USE
    ApiUse                                                                 = 2418,
    /// APMC-ABSTRACT-DEFINITION
    ApmcAbstractDefinition                                                 = 2027,
    /// APMC-ABSTRACT-FOREIGN-REFERENCE-DEF
    ApmcAbstractForeignReferenceDef                                        = 582,
    /// APMC-ABSTRACT-INSTANCE-REFERENCE-DEF
    ApmcAbstractInstanceReferenceDef                                       = 1870,
    /// APMC-ABSTRACT-INSTANCE-REFERENCE-VALUE
    ApmcAbstractInstanceReferenceValue                                     = 915,
    /// APMC-ABSTRACT-REFERENCE-VALUE
    ApmcAbstractReferenceValue                                             = 976,
    /// APMC-ABSTRACT-RESTRICTED-STRING-PARAM-DEF
    ApmcAbstractRestrictedStringParamDef                                   = 13,
    /// APMC-ABSTRACT-RESTRICTED-TEXTUAL-PARAM-VALUE
    ApmcAbstractRestrictedTextualParamValue                                = 2817,
    /// APMC-BOOLEAN-PARAM-DEF
    ApmcBooleanParamDef                                                    = 1084,
    /// APMC-CHOICE-CONTAINER-DEF
    ApmcChoiceContainerDef                                                 = 1836,
    /// APMC-CHOICE-CONTAINER-REFERENCE-DEF
    ApmcChoiceContainerReferenceDef                                        = 2388,
    /// APMC-CONFIGURATION-ELEMENT-DEF
    ApmcConfigurationElementDef                                            = 2137,
    /// APMC-CONTAINER-DEF
    ApmcContainerDef                                                       = 2611,
    /// APMC-CONTAINER-ELEMENT-DEF
    ApmcContainerElementDef                                                = 454,
    /// APMC-CONTAINER-ELEMENT-VALUE
    ApmcContainerElementValue                                              = 2193,
    /// APMC-CONTAINER-REFERENCE-DEF
    ApmcContainerReferenceDef                                              = 941,
    /// APMC-CONTAINER-REFERENCE-VALUE
    ApmcContainerReferenceValue                                            = 1817,
    /// APMC-CONTAINER-VALUE
    ApmcContainerValue                                                     = 2778,
    /// APMC-DEFINITION-COLLECTION
    ApmcDefinitionCollection                                               = 395,
    /// APMC-ENUMERATION-LITERAL-DEF
    ApmcEnumerationLiteralDef                                              = 802,
    /// APMC-ENUMERATION-PARAM-DEF
    ApmcEnumerationParamDef                                                = 854,
    /// APMC-FLOAT-PARAM-DEF
    ApmcFloatParamDef                                                      = 2046,
    /// APMC-FOREIGN-REFERENCE-DEF
    ApmcForeignReferenceDef                                                = 2353,
    /// APMC-FOREIGN-REFERENCE-VALUE
    ApmcForeignReferenceValue                                              = 2207,
    /// APMC-FUNCTIONAL-CLUSTER-DEF
    ApmcFunctionalClusterDef                                               = 2314,
    /// APMC-FUNCTIONAL-CLUSTER-VALUE
    ApmcFunctionalClusterValue                                             = 109,
    /// APMC-INSTANCE-REFERENCE-DEF
    ApmcInstanceReferenceDef                                               = 1834,
    /// APMC-INSTANCE-REFERENCE-VALUE
    ApmcInstanceReferenceValue                                             = 1383,
    /// APMC-INTEGER-PARAM-DEF
    ApmcIntegerParamDef                                                    = 1588,
    /// APMC-IP-V4-ADDRESS-PARAM-DEF
    ApmcIpV4AddressParamDef                                                = 2286,
    /// APMC-IP-V4-ADDRESS-PARAM-VALUE
    ApmcIpV4AddressParamValue                                              = 1559,
    /// APMC-IP-V6-ADDRESS-PARAM-DEF
    ApmcIpV6AddressParamDef                                                = 587,
    /// APMC-IP-V6-ADDRESS-PARAM-VALUE
    ApmcIpV6AddressParamValue                                              = 1197,
    /// APMC-MAC-ADDRESS-PARAM-DEF
    ApmcMacAddressParamDef                                                 = 1438,
    /// APMC-MAC-ADDRESS-PARAM-VALUE
    ApmcMacAddressParamValue                                               = 2796,
    /// APMC-NUMERICAL-PARAM-VALUE
    ApmcNumericalParamValue                                                = 718,
    /// APMC-PARAM-CONF-CONTAINER-DEF
    ApmcParamConfContainerDef                                              = 492,
    /// APMC-PARAMETER-DEF
    ApmcParameterDef                                                       = 399,
    /// APMC-PARAMETER-VALUE
    ApmcParameterValue                                                     = 2128,
    /// APMC-REFERENCE-DEF
    ApmcReferenceDef                                                       = 1395,
    /// APMC-REFERENCE-VALUE
    ApmcReferenceValue                                                     = 657,
    /// APMC-REVISION-LABEL-PARAM-DEF
    ApmcRevisionLabelParamDef                                              = 708,
    /// APMC-REVISION-LABEL-PARAM-VALUE
    ApmcRevisionLabelParamValue                                            = 1179,
    /// APMC-STRING-PARAM-DEF
    ApmcStringParamDef                                                     = 1248,
    /// APMC-STRONG-REVISION-LABEL-PARAM-DEF
    ApmcStrongRevisionLabelParamDef                                        = 2265,
    /// APMC-STRONG-REVISION-LABEL-PARAM-VALUE
    ApmcStrongRevisionLabelParamValue                                      = 607,
    /// APMC-TEXTUAL-PARAM-VALUE
    ApmcTextualParamValue                                                  = 1844,
    /// APMC-UPSTREAM-DOC-FOREIGN-REFERENCE-DEF
    ApmcUpstreamDocForeignReferenceDef                                     = 575,
    /// APMC-UPSTREAM-DOC-FOREIGN-REFERENCE-VALUE
    ApmcUpstreamDocForeignReferenceValue                                   = 865,
    /// APMC-UPSTREAM-DOC-INSTANCE-REFERENCE-DEF
    ApmcUpstreamDocInstanceReferenceDef                                    = 491,
    /// APMC-UPSTREAM-DOC-INSTANCE-REFERENCE-VALUE
    ApmcUpstreamDocInstanceReferenceValue                                  = 912,
    /// APMC-URI-FOREIGN-REFERENCE-DEF
    ApmcUriForeignReferenceDef                                             = 2213,
    /// APMC-URI-FOREIGN-REFERENCE-VALUE
    ApmcUriForeignReferenceValue                                           = 889,
    /// APMC-URI-INSTANCE-REFERENCE-DEF
    ApmcUriInstanceReferenceDef                                            = 1451,
    /// APMC-URI-INSTANCE-REFERENCE-VALUE
    ApmcUriInstanceReferenceValue                                          = 743,
    /// APMC-URI-PARAM-DEF
    ApmcUriParamDef                                                        = 1163,
    /// APMC-URI-PARAM-VALUE
    ApmcUriParamValue                                                      = 623,
    /// APMC-VALUE-COLLECTION
    ApmcValueCollection                                                    = 1542,
    /// APP-OS-TASK-PROXY-TO-ECU-TASK-PROXY-MAPPING
    AppOsTaskProxyToEcuTaskProxyMapping                                    = 1078,
    /// APPLICABILITY-INFO-SET
    ApplicabilityInfoSet                                                   = 2331,
    /// APPLICATION
    Application                                                            = 2064,
    /// APPLICATION-ACTION-ITEM
    ApplicationActionItem                                                  = 300,
    /// APPLICATION-ARRAY-DATA-TYPE
    ApplicationArrayDataType                                               = 1518,
    /// APPLICATION-ARRAY-ELEMENT
    ApplicationArrayElement                                                = 373,
    /// APPLICATION-ASSOC-MAP-DATA-TYPE
    ApplicationAssocMapDataType                                            = 1651,
    /// APPLICATION-ASSOC-MAP-ELEMENT
    ApplicationAssocMapElement                                             = 1174,
    /// APPLICATION-COMPOSITE-DATA-TYPE
    ApplicationCompositeDataType                                           = 459,
    /// APPLICATION-COMPOSITE-ELEMENT-DATA-PROTOTYPE
    ApplicationCompositeElementDataPrototype                               = 2587,
    /// APPLICATION-DATA-TYPE
    ApplicationDataType                                                    = 218,
    /// APPLICATION-DEFERRED-DATA-TYPE
    ApplicationDeferredDataType                                            = 519,
    /// APPLICATION-ENDPOINT
    ApplicationEndpoint                                                    = 62,
    /// APPLICATION-ERROR
    ApplicationError                                                       = 2220,
    /// APPLICATION-INTERFACE
    ApplicationInterface                                                   = 1257,
    /// APPLICATION-MODE-REQUEST-PHM-ACTION-ITEM
    ApplicationModeRequestPhmActionItem                                    = 1432,
    /// APPLICATION-ONLY
    ApplicationOnly                                                        = 1103,
    /// APPLICATION-PARTITION
    ApplicationPartition                                                   = 2589,
    /// APPLICATION-PARTITION-TO-ECU-PARTITION-MAPPING
    ApplicationPartitionToEcuPartitionMapping                              = 2665,
    /// APPLICATION-PRIMITIVE-DATA-TYPE
    ApplicationPrimitiveDataType                                           = 844,
    /// APPLICATION-RECORD-DATA-TYPE
    ApplicationRecordDataType                                              = 989,
    /// APPLICATION-RECORD-ELEMENT
    ApplicationRecordElement                                               = 1250,
    /// APPLICATION-SW-COMPONENT-TYPE
    ApplicationSwComponentType                                             = 543,
    /// APPLIED-STANDARD
    AppliedStandard                                                        = 85,
    /// AR
    Ar                                                                     = 1316,
    /// AR--CLIENT--SERVER
    ArClientServer                                                         = 1653,
    /// AR-ELEMENT
    ArElement                                                              = 181,
    /// AR-PACKAGE
    ArPackage                                                              = 539,
    /// ARBITRARY-EVENT-TRIGGERING
    ArbitraryEventTriggering                                               = 1165,
    /// ARBITRATION
    Arbitration                                                            = 2424,
    /// ARGUMENT-DATA-PROTOTYPE
    ArgumentDataPrototype                                                  = 2944,
    /// ARRAY
    Array                                                                  = 285,
    /// ARTIFACT-CHECKSUM
    ArtifactChecksum                                                       = 2761,
    /// ARTIFACT-CHECKSUM-TO-CRYPTO-PROVIDER-MAPPING
    ArtifactChecksumToCryptoProviderMapping                                = 2425,
    /// ARTIFACT-LOCATOR
    ArtifactLocator                                                        = 1806,
    /// AS
    As                                                                     = 1706,
    /// AS-IS
    AsIs                                                                   = 50,
    /// ASSEMBLY-SW-CONNECTOR
    AssemblySwConnector                                                    = 84,
    /// ASYMMETRIC-FROM-BYTE-ARRAY
    AsymmetricFromByteArray                                                = 501,
    /// ASYMMETRIC-TO-BYTE-ARRAY
    AsymmetricToByteArray                                                  = 849,
    /// ASYNCHRONOUS
    Asynchronous                                                           = 1492,
    /// ASYNCHRONOUS-SERVER-CALL-POINT
    AsynchronousServerCallPoint                                            = 2336,
    /// ASYNCHRONOUS-SERVER-CALL-RESULT-POINT
    AsynchronousServerCallResultPoint                                      = 2330,
    /// ASYNCHRONOUS-SERVER-CALL-RETURNS-EVENT
    AsynchronousServerCallReturnsEvent                                     = 2272,
    /// ATOMIC-SW-COMPONENT-TYPE
    AtomicSwComponentType                                                  = 2681,
    /// ATP-BLUEPRINT
    AtpBlueprint                                                           = 1859,
    /// ATP-BLUEPRINTABLE
    AtpBlueprintable                                                       = 1992,
    /// ATP-CLASSIFIER
    AtpClassifier                                                          = 466,
    /// ATP-DEFINITION
    AtpDefinition                                                          = 1619,
    /// ATP-FEATURE
    AtpFeature                                                             = 1802,
    /// ATP-PROTOTYPE
    AtpPrototype                                                           = 2208,
    /// ATP-STRUCTURE-ELEMENT
    AtpStructureElement                                                    = 768,
    /// ATP-TYPE
    AtpType                                                                = 1377,
    /// ATTRIBUTE-TAILORING
    AttributeTailoring                                                     = 2879,
    /// AUDIO-SAMPLE
    AudioSample                                                            = 203,
    /// AUTHENTICATE
    Authenticate                                                           = 10,
    /// AUTO
    Auto                                                                   = 741,
    /// AUTO-IP
    AutoIp                                                                 = 918,
    /// AUTO-IP--DOIP
    AutoIpDoip                                                             = 2713,
    /// AUTO-IPDHCPV-4
    AutoIpdhcpv4                                                           = 1755,
    /// AUTOMATIC
    Automatic                                                              = 1227,
    /// AUTONOMOUS
    Autonomous                                                             = 2120,
    /// AUTOSAR-DATA-PROTOTYPE
    AutosarDataPrototype                                                   = 325,
    /// AUTOSAR-DATA-TYPE
    AutosarDataType                                                        = 1952,
    /// AUTOSAR-OPERATION-ARGUMENT-INSTANCE
    AutosarOperationArgumentInstance                                       = 2938,
    /// AUTOSAR-VARIABLE-INSTANCE
    AutosarVariableInstance                                                = 2852,
    /// AVB--IEEE-802--1-AS
    AvbIeee802_1As                                                         = 903,
    /// AY
    Ay                                                                     = 333,
    /// AZ
    Az                                                                     = 2029,
    /// BA
    Ba                                                                     = 135,
    /// BACKGROUND-EVENT
    BackgroundEvent                                                        = 1940,
    /// BAM
    Bam                                                                    = 422,
    /// BAMCMDT
    Bamcmdt                                                                = 578,
    /// BASE-T
    BaseT                                                                  = 1303,
    /// BASE-TYPE
    BaseType                                                               = 1416,
    /// BASIC-SOFTWARE-MODE-MANAGER
    BasicSoftwareModeManager                                               = 1153,
    /// BAYER-BGGR
    BayerBggr                                                              = 1293,
    /// BAYER-GBRG
    BayerGbrg                                                              = 490,
    /// BAYER-GRBG
    BayerGrbg                                                              = 951,
    /// BAYER-RGGB
    BayerRggb                                                              = 2197,
    /// BE
    Be                                                                     = 1312,
    /// BEST-EFFORT
    BestEffort                                                             = 2457,
    /// BG
    Bg                                                                     = 1853,
    /// BH
    Bh                                                                     = 392,
    /// BI
    Bi                                                                     = 783,
    /// BIDIRECTIONAL
    Bidirectional                                                          = 2854,
    /// BINARY-MANIFEST-ADDRESSABLE-OBJECT
    BinaryManifestAddressableObject                                        = 2230,
    /// BINARY-MANIFEST-ITEM
    BinaryManifestItem                                                     = 2057,
    /// BINARY-MANIFEST-ITEM-DEFINITION
    BinaryManifestItemDefinition                                           = 1778,
    /// BINARY-MANIFEST-META-DATA-FIELD
    BinaryManifestMetaDataField                                            = 701,
    /// BINARY-MANIFEST-PROVIDE-RESOURCE
    BinaryManifestProvideResource                                          = 344,
    /// BINARY-MANIFEST-REQUIRE-RESOURCE
    BinaryManifestRequireResource                                          = 1841,
    /// BINARY-MANIFEST-RESOURCE
    BinaryManifestResource                                                 = 2037,
    /// BINARY-MANIFEST-RESOURCE-DEFINITION
    BinaryManifestResourceDefinition                                       = 1818,
    /// BLINK-MODE
    BlinkMode                                                              = 212,
    /// BLINK-OR-CONTINUOUS-ON-MODE
    BlinkOrContinuousOnMode                                                = 1498,
    /// BLOCK
    Block                                                                  = 1143,
    /// BLOCK-SOURCE
    BlockSource                                                            = 1455,
    /// BLOCK-STATE
    BlockState                                                             = 2406,
    /// BLUEPRINT-DERIVATION-TIME
    BlueprintDerivationTime                                                = 1258,
    /// BLUEPRINT-MAPPING-SET
    BlueprintMappingSet                                                    = 192,
    /// BMP
    Bmp                                                                    = 1299,
    /// BN
    Bn                                                                     = 2100,
    /// BO
    Bo                                                                     = 908,
    /// BOLD
    Bold                                                                   = 1896,
    /// BOLDITALIC
    Bolditalic                                                             = 2503,
    /// BONJOUR
    Bonjour                                                                = 1581,
    /// BOOLEAN
    Boolean                                                                = 2730,
    /// BOTTOM
    Bottom                                                                 = 2714,
    /// BR
    Br                                                                     = 70,
    /// BREAK
    Break                                                                  = 2058,
    /// BRIEF
    Brief                                                                  = 1819,
    /// BRIEF-BYPASSING-FILTERS
    BriefBypassingFilters                                                  = 1789,
    /// BROAD-R-REACH
    BroadRReach                                                            = 1180,
    /// BSW
    Bsw                                                                    = 2300,
    /// BSW-ASYNCHRONOUS-SERVER-CALL-POINT
    BswAsynchronousServerCallPoint                                         = 533,
    /// BSW-ASYNCHRONOUS-SERVER-CALL-RESULT-POINT
    BswAsynchronousServerCallResultPoint                                   = 1149,
    /// BSW-ASYNCHRONOUS-SERVER-CALL-RETURNS-EVENT
    BswAsynchronousServerCallReturnsEvent                                  = 843,
    /// BSW-BACKGROUND-EVENT
    BswBackgroundEvent                                                     = 1993,
    /// BSW-CALLED-ENTITY
    BswCalledEntity                                                        = 2881,
    /// BSW-COMPOSITION-TIMING
    BswCompositionTiming                                                   = 874,
    /// BSW-DATA-RECEIVED-EVENT
    BswDataReceivedEvent                                                   = 2565,
    /// BSW-DEBUG-INFO
    BswDebugInfo                                                           = 2360,
    /// BSW-DIRECT-CALL-POINT
    BswDirectCallPoint                                                     = 2703,
    /// BSW-DISTINGUISHED-PARTITION
    BswDistinguishedPartition                                              = 1288,
    /// BSW-ENTRY-RELATIONSHIP-SET
    BswEntryRelationshipSet                                                = 2007,
    /// BSW-EVENT
    BswEvent                                                               = 2899,
    /// BSW-EXTERNAL-TRIGGER-OCCURRED-EVENT
    BswExternalTriggerOccurredEvent                                        = 1712,
    /// BSW-IMPLEMENTATION
    BswImplementation                                                      = 2614,
    /// BSW-INTERNAL-BEHAVIOR
    BswInternalBehavior                                                    = 1846,
    /// BSW-INTERNAL-TRIGGER-OCCURRED-EVENT
    BswInternalTriggerOccurredEvent                                        = 1378,
    /// BSW-INTERNAL-TRIGGERING-POINT
    BswInternalTriggeringPoint                                             = 2760,
    /// BSW-INTERRUPT-ENTITY
    BswInterruptEntity                                                     = 2232,
    /// BSW-INTERRUPT-EVENT
    BswInterruptEvent                                                      = 5,
    /// BSW-M-ENTRY-CALL-RETURNED
    BswMEntryCallReturned                                                  = 891,
    /// BSW-M-ENTRY-CALLED
    BswMEntryCalled                                                        = 801,
    /// BSW-MGR-NEEDS
    BswMgrNeeds                                                            = 357,
    /// BSW-MODE-MANAGER-ERROR-EVENT
    BswModeManagerErrorEvent                                               = 1198,
    /// BSW-MODE-SWITCH-EVENT
    BswModeSwitchEvent                                                     = 2106,
    /// BSW-MODE-SWITCHED-ACK-EVENT
    BswModeSwitchedAckEvent                                                = 1676,
    /// BSW-MODULE-CALL-POINT
    BswModuleCallPoint                                                     = 2103,
    /// BSW-MODULE-CLIENT-SERVER-ENTRY
    BswModuleClientServerEntry                                             = 1137,
    /// BSW-MODULE-DEPENDENCY
    BswModuleDependency                                                    = 2026,
    /// BSW-MODULE-DESCRIPTION
    BswModuleDescription                                                   = 689,
    /// BSW-MODULE-ENTITY
    BswModuleEntity                                                        = 2616,
    /// BSW-MODULE-ENTITY-ACTIVATED
    BswModuleEntityActivated                                               = 790,
    /// BSW-MODULE-ENTITY-STARTED
    BswModuleEntityStarted                                                 = 1273,
    /// BSW-MODULE-ENTITY-TERMINATED
    BswModuleEntityTerminated                                              = 675,
    /// BSW-MODULE-ENTRY
    BswModuleEntry                                                         = 1989,
    /// BSW-MODULE-TIMING
    BswModuleTiming                                                        = 1545,
    /// BSW-OPERATION-INVOKED-EVENT
    BswOperationInvokedEvent                                               = 1290,
    /// BSW-OS-TASK-EXECUTION-EVENT
    BswOsTaskExecutionEvent                                                = 995,
    /// BSW-SCHEDULABLE-ENTITY
    BswSchedulableEntity                                                   = 121,
    /// BSW-SCHEDULE-EVENT
    BswScheduleEvent                                                       = 678,
    /// BSW-SCHEDULER-NAME-PREFIX
    BswSchedulerNamePrefix                                                 = 1277,
    /// BSW-SERVICE-DEPENDENCY-IDENT
    BswServiceDependencyIdent                                              = 779,
    /// BSW-SYNCHRONOUS-SERVER-CALL-POINT
    BswSynchronousServerCallPoint                                          = 2727,
    /// BSW-TIMING-EVENT
    BswTimingEvent                                                         = 765,
    /// BSW-VARIABLE-ACCESS
    BswVariableAccess                                                      = 2152,
    /// BT-REC-601
    BtRec601                                                               = 2556,
    /// BT-REC-709
    BtRec709                                                               = 510,
    /// BUILD
    Build                                                                  = 815,
    /// BUILD-ACTION
    BuildAction                                                            = 1331,
    /// BUILD-ACTION-ENTITY
    BuildActionEntity                                                      = 2452,
    /// BUILD-ACTION-ENVIRONMENT
    BuildActionEnvironment                                                 = 911,
    /// BUILD-ACTION-MANIFEST
    BuildActionManifest                                                    = 2664,
    /// BUILD-TYPE-DEBUG
    BuildTypeDebug                                                         = 310,
    /// BUILD-TYPE-RELEASE
    BuildTypeRelease                                                       = 98,
    /// BULK-NV-DATA-DESCRIPTOR
    BulkNvDataDescriptor                                                   = 2735,
    /// BURST-PATTERN-EVENT-TRIGGERING
    BurstPatternEventTriggering                                            = 2020,
    /// BUS-MIRROR-CHANNEL-MAPPING
    BusMirrorChannelMapping                                                = 1850,
    /// BUS-MIRROR-CHANNEL-MAPPING-CAN
    BusMirrorChannelMappingCan                                             = 2313,
    /// BUS-MIRROR-CHANNEL-MAPPING-FLEXRAY
    BusMirrorChannelMappingFlexray                                         = 2012,
    /// BUS-MIRROR-CHANNEL-MAPPING-IP
    BusMirrorChannelMappingIp                                              = 1129,
    /// BUS-MIRROR-CHANNEL-MAPPING-USER-DEFINED
    BusMirrorChannelMappingUserDefined                                     = 2399,
    /// BY-RECEPTION-TIMESTAMP
    ByReceptionTimestamp                                                   = 1333,
    /// BY-SOURCE-TIMESTAMP
    BySourceTimestamp                                                      = 1781,
    /// C
    C                                                                      = 1991,
    /// CA
    Ca                                                                     = 2502,
    /// CALCULATED
    Calculated                                                             = 7,
    /// CALIBRATION-OFFLINE
    CalibrationOffline                                                     = 2538,
    /// CALIBRATION-ONLINE
    CalibrationOnline                                                      = 1138,
    /// CALIBRATION-PARAMETER-VALUE-SET
    CalibrationParameterValueSet                                           = 1510,
    /// CALIBRATION-VARIABLES
    CalibrationVariables                                                   = 464,
    /// CALLBACK
    Callback                                                               = 2550,
    /// CALLOUT
    Callout                                                                = 2615,
    /// CALPRM
    Calprm                                                                 = 161,
    /// CAN
    Can                                                                    = 160,
    /// CAN-20
    Can20                                                                  = 703,
    /// CAN-BE-REMOVED
    CanBeRemoved                                                           = 2391,
    /// CAN-BE-TERMINATED
    CanBeTerminated                                                        = 2956,
    /// CAN-BE-TERMINATED-AND-RESTARTED
    CanBeTerminatedAndRestarted                                            = 281,
    /// CAN-BRIEF
    CanBrief                                                               = 402,
    /// CAN-CLUSTER
    CanCluster                                                             = 937,
    /// CAN-COMMUNICATION-CONNECTOR
    CanCommunicationConnector                                              = 185,
    /// CAN-COMMUNICATION-CONTROLLER
    CanCommunicationController                                             = 1003,
    /// CAN-FD
    CanFd                                                                  = 564,
    /// CAN-FRAME
    CanFrame                                                               = 2535,
    /// CAN-FRAME-TRIGGERING
    CanFrameTriggering                                                     = 149,
    /// CAN-NM-CLUSTER
    CanNmCluster                                                           = 1012,
    /// CAN-NM-NODE
    CanNmNode                                                              = 2317,
    /// CAN-PHYSICAL-CHANNEL
    CanPhysicalChannel                                                     = 69,
    /// CAN-SEC-CONNECTIVITY-ASSOCIATION
    CanSecConnectivityAssociation                                          = 1878,
    /// CAN-SEC-SECURE-CHANNEL
    CanSecSecureChannel                                                    = 724,
    /// CAN-TP-ADDRESS
    CanTpAddress                                                           = 1190,
    /// CAN-TP-CHANNEL
    CanTpChannel                                                           = 648,
    /// CAN-TP-CONFIG
    CanTpConfig                                                            = 280,
    /// CAN-TP-NODE
    CanTpNode                                                              = 662,
    /// CAN-XL-PROPS
    CanXlProps                                                             = 1672,
    /// CANCEL
    Cancel                                                                 = 1046,
    /// CANCEL-CAMPAIGN
    CancelCampaign                                                         = 549,
    /// CANNOT-BE-REMOVED
    CannotBeRemoved                                                        = 1532,
    /// CAPTION
    Caption                                                                = 1479,
    /// CAPTURE-ASYNCHRONOUS-TO-REPORTING
    CaptureAsynchronousToReporting                                         = 2160,
    /// CAPTURE-ASYNCHRONOUSLY-TO-REPORTING
    CaptureAsynchronouslyToReporting                                       = 2184,
    /// CAPTURE-SYNCHRONOUS-TO-REPORTING
    CaptureSynchronousToReporting                                          = 2368,
    /// CAPTURE-SYNCHRONOUSLY-TO-REPORTING
    CaptureSynchronouslyToReporting                                        = 296,
    /// CAT-1
    Cat1                                                                   = 1707,
    /// CAT-2
    Cat2                                                                   = 2917,
    /// CAUTION
    Caution                                                                = 2011,
    /// CENTER
    Center                                                                 = 615,
    /// CHANNEL-A
    ChannelA                                                               = 2470,
    /// CHANNEL-B
    ChannelB                                                               = 1015,
    /// CHAPTER
    Chapter                                                                = 1582,
    /// CHARGE-MANAGER-NEEDS
    ChargeManagerNeeds                                                     = 1221,
    /// CHECKPOINT-TRANSITION
    CheckpointTransition                                                   = 1739,
    /// CIRCLE
    Circle                                                                 = 2270,
    /// CLASS-CONTENT-CONDITIONAL
    ClassContentConditional                                                = 2516,
    /// CLASSIC
    Classic                                                                = 1756,
    /// CLEAR
    Clear                                                                  = 1928,
    /// CLEAR-ALL-DTCS
    ClearAllDtcs                                                           = 96,
    /// CLEAR-DYNAMICALLY-DEFINE-DATA-IDENTIFIER
    ClearDynamicallyDefineDataIdentifier                                   = 2592,
    /// CLIENT-AUTHENTICATE
    ClientAuthenticate                                                     = 1269,
    /// CLIENT-DECRYPT
    ClientDecrypt                                                          = 2527,
    /// CLIENT-ENCRYPT
    ClientEncrypt                                                          = 1971,
    /// CLIENT-ID-DEFINITION
    ClientIdDefinition                                                     = 2447,
    /// CLIENT-ID-DEFINITION-SET
    ClientIdDefinitionSet                                                  = 1253,
    /// CLIENT-MAC-GENERATE
    ClientMacGenerate                                                      = 2909,
    /// CLIENT-MAC-VERIFY
    ClientMacVerify                                                        = 888,
    /// CLIENT-SERVER-INTERFACE
    ClientServerInterface                                                  = 793,
    /// CLIENT-SERVER-INTERFACE-MAPPING
    ClientServerInterfaceMapping                                           = 773,
    /// CLIENT-SERVER-INTERFACE-TO-BSW-MODULE-ENTRY-BLUEPRINT-MAPPING
    ClientServerInterfaceToBswModuleEntryBlueprintMapping                  = 789,
    /// CLIENT-SERVER-OPERATION
    ClientServerOperation                                                  = 2078,
    /// CLIENT-VERIFY
    ClientVerify                                                           = 520,
    /// CLOSED
    Closed                                                                 = 511,
    /// CM-MODULE-INSTANTIATION
    CmModuleInstantiation                                                  = 1064,
    /// CMDT
    Cmdt                                                                   = 133,
    /// CO
    Co                                                                     = 1868,
    /// CODE
    Code                                                                   = 73,
    /// CODE-GENERATION-TIME
    CodeGenerationTime                                                     = 2551,
    /// CODEGENERATION
    Codegeneration                                                         = 1729,
    /// COLDSTART
    Coldstart                                                              = 754,
    /// COLLECTABLE-ELEMENT
    CollectableElement                                                     = 1355,
    /// COLLECTION
    Collection                                                             = 1929,
    /// COLOR-AWARE
    ColorAware                                                             = 2768,
    /// COLOR-BLIND
    ColorBlind                                                             = 108,
    /// COM-AXIS
    ComAxis                                                                = 677,
    /// COM-CERTIFICATE-TO-CRYPTO-CERTIFICATE-MAPPING
    ComCertificateToCryptoCertificateMapping                               = 2323,
    /// COM-EVENT-GRANT
    ComEventGrant                                                          = 2803,
    /// COM-EVENT-GRANT-DESIGN
    ComEventGrantDesign                                                    = 46,
    /// COM-FIELD-GRANT
    ComFieldGrant                                                          = 2902,
    /// COM-FIELD-GRANT-DESIGN
    ComFieldGrantDesign                                                    = 1381,
    /// COM-FIND-SERVICE-GRANT
    ComFindServiceGrant                                                    = 87,
    /// COM-FIND-SERVICE-GRANT-DESIGN
    ComFindServiceGrantDesign                                              = 328,
    /// COM-GRANT
    ComGrant                                                               = 2043,
    /// COM-GRANT-DESIGN
    ComGrantDesign                                                         = 431,
    /// COM-KEY-TO-CRYPTO-KEY-SLOT-MAPPING
    ComKeyToCryptoKeySlotMapping                                           = 118,
    /// COM-MANAGEMENT-MAPPING
    ComManagementMapping                                                   = 2087,
    /// COM-MANAGER
    ComManager                                                             = 2747,
    /// COM-METHOD-GRANT
    ComMethodGrant                                                         = 943,
    /// COM-METHOD-GRANT-DESIGN
    ComMethodGrantDesign                                                   = 547,
    /// COM-MGR-USER-NEEDS
    ComMgrUserNeeds                                                        = 574,
    /// COM-OFFER-SERVICE-GRANT
    ComOfferServiceGrant                                                   = 562,
    /// COM-OFFER-SERVICE-GRANT-DESIGN
    ComOfferServiceGrantDesign                                             = 2656,
    /// COM-SEC-OC-TO-CRYPTO-KEY-SLOT-MAPPING
    ComSecOcToCryptoKeySlotMapping                                         = 2401,
    /// COM-TRIGGER-GRANT
    ComTriggerGrant                                                        = 557,
    /// COM-TRIGGER-GRANT-DESIGN
    ComTriggerGrantDesign                                                  = 178,
    /// COMM-CONNECTOR-PORT
    CommConnectorPort                                                      = 262,
    /// COMMAND-LINE-LONG-FORM
    CommandLineLongForm                                                    = 1604,
    /// COMMAND-LINE-SHORT-FORM
    CommandLineShortForm                                                   = 2528,
    /// COMMAND-LINE-SIMPLE-FORM
    CommandLineSimpleForm                                                  = 771,
    /// COMMON
    Common                                                                 = 258,
    /// COMMUNICATION-CLUSTER
    CommunicationCluster                                                   = 67,
    /// COMMUNICATION-CONNECTOR
    CommunicationConnector                                                 = 1005,
    /// COMMUNICATION-CONTROLLER
    CommunicationController                                                = 1344,
    /// COMMUNICATION-INTER-ECU
    CommunicationInterEcu                                                  = 2522,
    /// COMMUNICATION-INTRA-PARTITION
    CommunicationIntraPartition                                            = 110,
    /// COMPILE
    Compile                                                                = 1188,
    /// COMPILER
    Compiler                                                               = 923,
    /// COMPLEX-DEVICE-DRIVER-SW-COMPONENT-TYPE
    ComplexDeviceDriverSwComponentType                                     = 1731,
    /// COMPLEXEVENT
    Complexevent                                                           = 2107,
    /// COMPOSITE-INTERFACE
    CompositeInterface                                                     = 646,
    /// COMPOSITION-P-PORT-TO-EXECUTABLE-P-PORT-MAPPING
    CompositionPPortToExecutablePPortMapping                               = 2766,
    /// COMPOSITION-PORT-TO-EXECUTABLE-PORT-MAPPING
    CompositionPortToExecutablePortMapping                                 = 486,
    /// COMPOSITION-R-PORT-TO-EXECUTABLE-R-PORT-MAPPING
    CompositionRPortToExecutableRPortMapping                               = 2733,
    /// COMPOSITION-SW-COMPONENT-TYPE
    CompositionSwComponentType                                             = 195,
    /// COMPU-METHOD
    CompuMethod                                                            = 2358,
    /// COM_AXIS
    Comaxis                                                                = 1967,
    /// CONCRETE
    Concrete                                                               = 1321,
    /// CONCRETE-CLASS-TAILORING
    ConcreteClassTailoring                                                 = 38,
    /// CONCRETE-PATTERN-EVENT-TRIGGERING
    ConcretePatternEventTriggering                                         = 1869,
    /// CONDITIONAL
    Conditional                                                            = 2510,
    /// CONFIDENTIALITY-OFFSET--0
    ConfidentialityOffset0                                                 = 1767,
    /// CONFIDENTIALITY-OFFSET--30
    ConfidentialityOffset30                                                = 1380,
    /// CONFIDENTIALITY-OFFSET--50
    ConfidentialityOffset50                                                = 155,
    /// CONFIG-DATA
    ConfigData                                                             = 1041,
    /// CONFIGURED
    Configured                                                             = 998,
    /// CONFIRMED
    Confirmed                                                              = 56,
    /// CONFIRMED-DTC-BIT
    ConfirmedDtcBit                                                        = 722,
    /// CONNECT
    Connect                                                                = 37,
    /// CONSISTENCY-MECHANISM-REQUIRED
    ConsistencyMechanismRequired                                           = 384,
    /// CONSISTENCY-NEEDS
    ConsistencyNeeds                                                       = 1852,
    /// CONSISTENCY-NEEDS-BLUEPRINT-SET
    ConsistencyNeedsBlueprintSet                                           = 2619,
    /// CONSOLE
    Console                                                                = 2691,
    /// CONST
    Const                                                                  = 2438,
    /// CONSTANT-SPECIFICATION
    ConstantSpecification                                                  = 276,
    /// CONSTANT-SPECIFICATION-MAPPING-SET
    ConstantSpecificationMappingSet                                        = 1410,
    /// CONSTRAINT-TAILORING
    ConstraintTailoring                                                    = 1370,
    /// CONSUMED-EVENT-GROUP
    ConsumedEventGroup                                                     = 228,
    /// CONSUMED-PROVIDED-SERVICE-INSTANCE-GROUP
    ConsumedProvidedServiceInstanceGroup                                   = 852,
    /// CONSUMED-SERVICE-INSTANCE
    ConsumedServiceInstance                                                = 462,
    /// CONSUMER
    Consumer                                                               = 921,
    /// CONTAINER-I-PDU
    ContainerIPdu                                                          = 2035,
    /// CONTENTFILTER
    Contentfilter                                                          = 669,
    /// CONTINUE-AT-IT-POSITION
    ContinueAtItPosition                                                   = 2536,
    /// CONTINUOUS-ON-MODE
    ContinuousOnMode                                                       = 636,
    /// COUPLING-ELEMENT
    CouplingElement                                                        = 35,
    /// COUPLING-ELEMENT-ABSTRACT-DETAILS
    CouplingElementAbstractDetails                                         = 505,
    /// COUPLING-ELEMENT-SWITCH-DETAILS
    CouplingElementSwitchDetails                                           = 984,
    /// COUPLING-PORT
    CouplingPort                                                           = 1228,
    /// COUPLING-PORT-ABSTRACT-SHAPER
    CouplingPortAbstractShaper                                             = 2644,
    /// COUPLING-PORT-ASYNCHRONOUS-TRAFFIC-SHAPER
    CouplingPortAsynchronousTrafficShaper                                  = 905,
    /// COUPLING-PORT-CREDIT-BASED-SHAPER
    CouplingPortCreditBasedShaper                                          = 1437,
    /// COUPLING-PORT-ENHANCED-TRAFFIC-SHAPER
    CouplingPortEnhancedTrafficShaper                                      = 1363,
    /// COUPLING-PORT-FIFO
    CouplingPortFifo                                                       = 2129,
    /// COUPLING-PORT-SCHEDULER
    CouplingPortScheduler                                                  = 2507,
    /// COUPLING-PORT-SHAPER
    CouplingPortShaper                                                     = 2403,
    /// COUPLING-PORT-STRUCTURAL-ELEMENT
    CouplingPortStructuralElement                                          = 1124,
    /// COUPLING-PORT-TRAFFIC-CLASS-ASSIGNMENT
    CouplingPortTrafficClassAssignment                                     = 345,
    /// CP
    Cp                                                                     = 433,
    /// CP-SOFTWARE-CLUSTER
    CpSoftwareCluster                                                      = 970,
    /// CP-SOFTWARE-CLUSTER-BINARY-MANIFEST-DESCRIPTOR
    CpSoftwareClusterBinaryManifestDescriptor                              = 2499,
    /// CP-SOFTWARE-CLUSTER-COMMUNICATION-RESOURCE
    CpSoftwareClusterCommunicationResource                                 = 614,
    /// CP-SOFTWARE-CLUSTER-MAPPING-SET
    CpSoftwareClusterMappingSet                                            = 1160,
    /// CP-SOFTWARE-CLUSTER-RESOURCE
    CpSoftwareClusterResource                                              = 283,
    /// CP-SOFTWARE-CLUSTER-RESOURCE-POOL
    CpSoftwareClusterResourcePool                                          = 695,
    /// CP-SOFTWARE-CLUSTER-RESOURCE-TO-APPLICATION-PARTITION-MAPPING
    CpSoftwareClusterResourceToApplicationPartitionMapping                 = 2444,
    /// CP-SOFTWARE-CLUSTER-SERVICE-RESOURCE
    CpSoftwareClusterServiceResource                                       = 2251,
    /// CP-SOFTWARE-CLUSTER-TO-APPLICATION-PARTITION-MAPPING
    CpSoftwareClusterToApplicationPartitionMapping                         = 2718,
    /// CP-SOFTWARE-CLUSTER-TO-ECU-INSTANCE-MAPPING
    CpSoftwareClusterToEcuInstanceMapping                                  = 1760,
    /// CP-SOFTWARE-CLUSTER-TO-RESOURCE-MAPPING
    CpSoftwareClusterToResourceMapping                                     = 531,
    /// CP-SW-CLUSTER-RESOURCE-TO-DIAG-DATA-ELEM-MAPPING
    CpSwClusterResourceToDiagDataElemMapping                               = 745,
    /// CP-SW-CLUSTER-RESOURCE-TO-DIAG-FUNCTION-ID-MAPPING
    CpSwClusterResourceToDiagFunctionIdMapping                             = 473,
    /// CP-SW-CLUSTER-TO-DIAG-EVENT-MAPPING
    CpSwClusterToDiagEventMapping                                          = 2945,
    /// CP-SW-CLUSTER-TO-DIAG-ROUTINE-SUBFUNCTION-MAPPING
    CpSwClusterToDiagRoutineSubfunctionMapping                             = 2240,
    /// CPP
    Cpp                                                                    = 1614,
    /// CPP-IMPLEMENTATION-DATA-TYPE
    CppImplementationDataType                                              = 4,
    /// CPP-IMPLEMENTATION-DATA-TYPE-CONTEXT-TARGET
    CppImplementationDataTypeContextTarget                                 = 2258,
    /// CPP-IMPLEMENTATION-DATA-TYPE-ELEMENT
    CppImplementationDataTypeElement                                       = 2581,
    /// CRC-IGNORED
    CrcIgnored                                                             = 2456,
    /// CRC-NOT-SUPPORTED
    CrcNotSupported                                                        = 2462,
    /// CRC-NOT-VALIDATED
    CrcNotValidated                                                        = 1876,
    /// CRC-OPTIONAL
    CrcOptional                                                            = 1867,
    /// CRC-SUPPORTED
    CrcSupported                                                           = 2690,
    /// CRC-VALIDATED
    CrcValidated                                                           = 2383,
    /// CREATED-BY-INTEGRATOR
    CreatedByIntegrator                                                    = 1329,
    /// CRYPTO-CERTIFICATE
    CryptoCertificate                                                      = 1995,
    /// CRYPTO-CERTIFICATE-GROUP
    CryptoCertificateGroup                                                 = 2633,
    /// CRYPTO-CERTIFICATE-GROUP-INTERFACE
    CryptoCertificateGroupInterface                                        = 1531,
    /// CRYPTO-CERTIFICATE-GROUP-TO-PORT-PROTOTYPE-MAPPING
    CryptoCertificateGroupToPortPrototypeMapping                           = 2246,
    /// CRYPTO-CERTIFICATE-INTERFACE
    CryptoCertificateInterface                                             = 1076,
    /// CRYPTO-CERTIFICATE-KEY-SLOT-NEEDS
    CryptoCertificateKeySlotNeeds                                          = 233,
    /// CRYPTO-CERTIFICATE-TO-PORT-PROTOTYPE-MAPPING
    CryptoCertificateToPortPrototypeMapping                                = 2033,
    /// CRYPTO-DRIVER
    CryptoDriver                                                           = 2496,
    /// CRYPTO-ELLIPTIC-CURVE-PROPS
    CryptoEllipticCurveProps                                               = 1037,
    /// CRYPTO-INTERFACE
    CryptoInterface                                                        = 731,
    /// CRYPTO-JOB
    CryptoJob                                                              = 545,
    /// CRYPTO-KEY-MANAGEMENT
    CryptoKeyManagement                                                    = 1831,
    /// CRYPTO-KEY-MANAGEMENT-NEEDS
    CryptoKeyManagementNeeds                                               = 1594,
    /// CRYPTO-KEY-SLOT
    CryptoKeySlot                                                          = 476,
    /// CRYPTO-KEY-SLOT-CLIENT-INTERFACE
    CryptoKeySlotClientInterface                                           = 2271,
    /// CRYPTO-KEY-SLOT-DESIGN
    CryptoKeySlotDesign                                                    = 2098,
    /// CRYPTO-KEY-SLOT-INTERFACE
    CryptoKeySlotInterface                                                 = 1104,
    /// CRYPTO-KEY-SLOT-TO-CLIENT-PORT-PROTOTYPE-MAPPING
    CryptoKeySlotToClientPortPrototypeMapping                              = 1481,
    /// CRYPTO-KEY-SLOT-TO-PORT-PROTOTYPE-MAPPING
    CryptoKeySlotToPortPrototypeMapping                                    = 2423,
    /// CRYPTO-KEY-SLOT-USAGE-DESIGN
    CryptoKeySlotUsageDesign                                               = 1547,
    /// CRYPTO-KEY-SLOT-USAGE-DESIGN-MAPPING
    CryptoKeySlotUsageDesignMapping                                        = 2602,
    /// CRYPTO-KEY-SLOT-USER-DESIGN
    CryptoKeySlotUserDesign                                                = 2493,
    /// CRYPTO-KEY-SLOT-USER-DESIGN-MAPPING
    CryptoKeySlotUserDesignMapping                                         = 2449,
    /// CRYPTO-MODULE-INSTANTIATION
    CryptoModuleInstantiation                                              = 1685,
    /// CRYPTO-NEED
    CryptoNeed                                                             = 2850,
    /// CRYPTO-NEED-TO-CRYPTO-JOB-MAPPING
    CryptoNeedToCryptoJobMapping                                           = 1824,
    /// CRYPTO-NEED-TO-PORT-PROTOTYPE-MAPPING
    CryptoNeedToPortPrototypeMapping                                       = 2677,
    /// CRYPTO-NEEDS
    CryptoNeeds                                                            = 961,
    /// CRYPTO-PRIMITIVE
    CryptoPrimitive                                                        = 2640,
    /// CRYPTO-PROVIDER
    CryptoProvider                                                         = 2539,
    /// CRYPTO-PROVIDER-INTERFACE
    CryptoProviderInterface                                                = 2947,
    /// CRYPTO-PROVIDER-TO-PORT-PROTOTYPE-MAPPING
    CryptoProviderToPortPrototypeMapping                                   = 1958,
    /// CRYPTO-SERVICE-CERTIFICATE
    CryptoServiceCertificate                                               = 671,
    /// CRYPTO-SERVICE-JOB-NEEDS
    CryptoServiceJobNeeds                                                  = 2045,
    /// CRYPTO-SERVICE-KEY
    CryptoServiceKey                                                       = 1351,
    /// CRYPTO-SERVICE-MANAGER
    CryptoServiceManager                                                   = 878,
    /// CRYPTO-SERVICE-MAPPING
    CryptoServiceMapping                                                   = 2024,
    /// CRYPTO-SERVICE-NEEDS
    CryptoServiceNeeds                                                     = 831,
    /// CRYPTO-SERVICE-PRIMITIVE
    CryptoServicePrimitive                                                 = 274,
    /// CRYPTO-SERVICE-QUEUE
    CryptoServiceQueue                                                     = 2808,
    /// CRYPTO-SIGNATURE-SCHEME
    CryptoSignatureScheme                                                  = 916,
    /// CRYPTO-TRUST-MASTER-INTERFACE
    CryptoTrustMasterInterface                                             = 1733,
    /// CS
    Cs                                                                     = 236,
    /// CSERS
    Csers                                                                  = 2702,
    /// CURVE-AXIS
    CurveAxis                                                              = 2050,
    /// CURVE_AXIS
    Curveaxis                                                              = 55,
    /// CUSTOM
    Custom                                                                 = 592,
    /// CUSTOM-CPP-IMPLEMENTATION-DATA-TYPE
    CustomCppImplementationDataType                                        = 437,
    /// CVC
    Cvc                                                                    = 544,
    /// CY
    Cy                                                                     = 1506,
    /// CYCLE-REPETITION-1
    CycleRepetition1                                                       = 273,
    /// CYCLE-REPETITION-10
    CycleRepetition10                                                      = 488,
    /// CYCLE-REPETITION-16
    CycleRepetition16                                                      = 326,
    /// CYCLE-REPETITION-2
    CycleRepetition2                                                       = 2262,
    /// CYCLE-REPETITION-20
    CycleRepetition20                                                      = 2544,
    /// CYCLE-REPETITION-32
    CycleRepetition32                                                      = 527,
    /// CYCLE-REPETITION-4
    CycleRepetition4                                                       = 846,
    /// CYCLE-REPETITION-40
    CycleRepetition40                                                      = 465,
    /// CYCLE-REPETITION-5
    CycleRepetition5                                                       = 1835,
    /// CYCLE-REPETITION-50
    CycleRepetition50                                                      = 959,
    /// CYCLE-REPETITION-64
    CycleRepetition64                                                      = 2906,
    /// CYCLE-REPETITION-8
    CycleRepetition8                                                       = 563,
    /// CYCLIC
    Cyclic                                                                 = 1050,
    /// CYCLIC-AND-ON-CHANGE
    CyclicAndOnChange                                                      = 498,
    /// CYCLIC-HANDLING-COM-DATA-TO-OS-TASK-PROXY-MAPPING
    CyclicHandlingComDataToOsTaskProxyMapping                              = 188,
    /// DA
    Da                                                                     = 2631,
    /// DATA-CONSTR
    DataConstr                                                             = 1271,
    /// DATA-EXCHANGE-POINT
    DataExchangePoint                                                      = 52,
    /// DATA-FORMAT-ELEMENT-REFERENCE
    DataFormatElementReference                                             = 576,
    /// DATA-FORMAT-ELEMENT-SCOPE
    DataFormatElementScope                                                 = 736,
    /// DATA-INTERFACE
    DataInterface                                                          = 2381,
    /// DATA-PROTOTYPE
    DataPrototype                                                          = 184,
    /// DATA-PROTOTYPE-GROUP
    DataPrototypeGroup                                                     = 1225,
    /// DATA-PROTOTYPE-TRANSFORMATION-PROPS-IDENT
    DataPrototypeTransformationPropsIdent                                  = 2486,
    /// DATA-RECEIVE-ERROR-EVENT
    DataReceiveErrorEvent                                                  = 311,
    /// DATA-RECEIVED-EVENT
    DataReceivedEvent                                                      = 2316,
    /// DATA-SEND-COMPLETED-EVENT
    DataSendCompletedEvent                                                 = 1364,
    /// DATA-TRANSFORMATION
    DataTransformation                                                     = 1885,
    /// DATA-TRANSFORMATION-SET
    DataTransformationSet                                                  = 1161,
    /// DATA-TYPE-MAPPING-SET
    DataTypeMappingSet                                                     = 2260,
    /// DATA-WRITE-COMPLETED-EVENT
    DataWriteCompletedEvent                                                = 1112,
    /// DCM-I-PDU
    DcmIPdu                                                                = 1060,
    /// DDS-ABSTRACT-SERVICE-INSTANCE-ELEMENT-CP
    DdsAbstractServiceInstanceElementCp                                    = 2873,
    /// DDS-CP-CONFIG
    DdsCpConfig                                                            = 772,
    /// DDS-CP-CONSUMED-SERVICE-INSTANCE
    DdsCpConsumedServiceInstance                                           = 1006,
    /// DDS-CP-DOMAIN
    DdsCpDomain                                                            = 2347,
    /// DDS-CP-PARTITION
    DdsCpPartition                                                         = 457,
    /// DDS-CP-PROVIDED-SERVICE-INSTANCE
    DdsCpProvidedServiceInstance                                           = 284,
    /// DDS-CP-QOS-PROFILE
    DdsCpQosProfile                                                        = 2124,
    /// DDS-CP-SERVICE-INSTANCE
    DdsCpServiceInstance                                                   = 435,
    /// DDS-CP-TOPIC
    DdsCpTopic                                                             = 2373,
    /// DDS-DOMAIN-RANGE
    DdsDomainRange                                                         = 877,
    /// DDS-EVENT-DEPLOYMENT
    DdsEventDeployment                                                     = 2266,
    /// DDS-FIELD-DEPLOYMENT
    DdsFieldDeployment                                                     = 2352,
    /// DDS-METHOD-DEPLOYMENT
    DdsMethodDeployment                                                    = 2256,
    /// DDS-PROVIDED-SERVICE-INSTANCE
    DdsProvidedServiceInstance                                             = 53,
    /// DDS-REQUIRED-SERVICE-INSTANCE
    DdsRequiredServiceInstance                                             = 322,
    /// DDS-RPC-SERVICE-DEPLOYMENT
    DdsRpcServiceDeployment                                                = 2710,
    /// DDS-SECURE-COM-PROPS
    DdsSecureComProps                                                      = 1669,
    /// DDS-SECURE-GOVERNANCE
    DdsSecureGovernance                                                    = 1439,
    /// DDS-SERVICE
    DdsService                                                             = 1335,
    /// DDS-SERVICE-INSTANCE-EVENT-CP
    DdsServiceInstanceEventCp                                              = 1111,
    /// DDS-SERVICE-INSTANCE-FIELD-CP
    DdsServiceInstanceFieldCp                                              = 2701,
    /// DDS-SERVICE-INSTANCE-OPERATION-CP
    DdsServiceInstanceOperationCp                                          = 693,
    /// DDS-SERVICE-INSTANCE-TO-MACHINE-MAPPING
    DdsServiceInstanceToMachineMapping                                     = 1018,
    /// DDS-SERVICE-INTERFACE-DEPLOYMENT
    DdsServiceInterfaceDeployment                                          = 2725,
    /// DDS-SIGNAL
    DdsSignal                                                              = 2521,
    /// DDS-TOPIC-ACCESS-RULE
    DdsTopicAccessRule                                                     = 2051,
    /// DE
    De                                                                     = 810,
    /// DEADLINE-SUPERVISION
    DeadlineSupervision                                                    = 341,
    /// DEBOUNCE-DATA
    DebounceData                                                           = 2832,
    /// DEBUG
    Debug                                                                  = 2517,
    /// DECREASING
    Decreasing                                                             = 817,
    /// DEDICATED
    Dedicated                                                              = 1313,
    /// DEF-ITEM
    DefItem                                                                = 1741,
    /// DEFAULT
    Default                                                                = 2243,
    /// DEFAULT-ERROR-TRACER
    DefaultErrorTracer                                                     = 72,
    /// DEFAULT-IF-REVISION-UPDATE
    DefaultIfRevisionUpdate                                                = 2093,
    /// DEFAULT-IF-UNDEFINED
    DefaultIfUndefined                                                     = 1583,
    /// DEFAULT-MODE
    DefaultMode                                                            = 450,
    /// DEFAULT-TRACE-STATE-DISABLED
    DefaultTraceStateDisabled                                              = 1224,
    /// DEFAULT-TRACE-STATE-ENABLED
    DefaultTraceStateEnabled                                               = 2419,
    /// DEFAULT-TRIGGER
    DefaultTrigger                                                         = 2117,
    /// DEFERRED
    Deferred                                                               = 1081,
    /// DEFICIT-ROUND-ROBIN
    DeficitRoundRobin                                                      = 2376,
    /// DEFINE-BY-IDENTIFIER
    DefineByIdentifier                                                     = 1638,
    /// DEFINE-BY-MEMORY-ADDRESS
    DefineByMemoryAddress                                                  = 152,
    /// DEFLATE
    Deflate                                                                = 665,
    /// DELEGATION-SW-CONNECTOR
    DelegationSwConnector                                                  = 2293,
    /// DELETE
    Delete                                                                 = 1201,
    /// DELETE-OLDEST
    DeleteOldest                                                           = 2099,
    /// DEPENDANT
    Dependant                                                              = 1304,
    /// DEPENDENCY-ON-ARTIFACT
    DependencyOnArtifact                                                   = 598,
    /// DERIVED-FROM
    DerivedFrom                                                            = 2084,
    /// DERIVED-FROM-DESIGN
    DerivedFromDesign                                                      = 2448,
    /// DESCENDANT
    Descendant                                                             = 2762,
    /// DESELECTED
    Deselected                                                             = 169,
    /// DETAILED
    Detailed                                                               = 1719,
    /// DETAILED-BYPASSING-FILTERS
    DetailedBypassingFilters                                               = 2002,
    /// DETERMINISTIC-CLIENT
    DeterministicClient                                                    = 22,
    /// DETERMINISTIC-CLIENT-RESOURCE-NEEDS
    DeterministicClientResourceNeeds                                       = 162,
    /// DETERMINISTIC-SYNC-INSTANTIATION
    DeterministicSyncInstantiation                                         = 1979,
    /// DETERMINISTIC-SYNC-MASTER
    DeterministicSyncMaster                                                = 924,
    /// DETERMINISTIC-SYNC-MASTER-TO-TIME-BASE-CONSUMER-MAPPING
    DeterministicSyncMasterToTimeBaseConsumerMapping                       = 2659,
    /// DEVELOPMENT
    Development                                                            = 761,
    /// DEVELOPMENT-ERROR
    DevelopmentError                                                       = 234,
    /// DEVELOPMENT-ERROR-TRACER
    DevelopmentErrorTracer                                                 = 496,
    /// DHCPV-4
    Dhcpv4                                                                 = 2459,
    /// DHCPV-6
    Dhcpv6                                                                 = 2252,
    /// DIAG-EVENT-DEBOUNCE-ALGORITHM
    DiagEventDebounceAlgorithm                                             = 1291,
    /// DIAG-EVENT-DEBOUNCE-COUNTER-BASED
    DiagEventDebounceCounterBased                                          = 940,
    /// DIAG-EVENT-DEBOUNCE-MONITOR-INTERNAL
    DiagEventDebounceMonitorInternal                                       = 2711,
    /// DIAG-EVENT-DEBOUNCE-TIME-BASED
    DiagEventDebounceTimeBased                                             = 2309,
    /// DIAG-REQUEST
    DiagRequest                                                            = 1949,
    /// DIAG-RESPONSE
    DiagResponse                                                           = 2836,
    /// DIAGNOSTIC-ABSTRACT-ALIAS-EVENT
    DiagnosticAbstractAliasEvent                                           = 1966,
    /// DIAGNOSTIC-ABSTRACT-DATA-IDENTIFIER
    DiagnosticAbstractDataIdentifier                                       = 1300,
    /// DIAGNOSTIC-ABSTRACT-DATA-IDENTIFIER-INTERFACE
    DiagnosticAbstractDataIdentifierInterface                              = 2916,
    /// DIAGNOSTIC-ABSTRACT-INPUT-OUTPUT-CONTROL-INTERFACE
    DiagnosticAbstractInputOutputControlInterface                          = 1574,
    /// DIAGNOSTIC-ABSTRACT-ROUTINE-INTERFACE
    DiagnosticAbstractRoutineInterface                                     = 785,
    /// DIAGNOSTIC-ABSTRACT-SOVD-CONTENT
    DiagnosticAbstractSovdContent                                          = 1340,
    /// DIAGNOSTIC-ABSTRACT-SOVD-CONTENT-INTERFACE
    DiagnosticAbstractSovdContentInterface                                 = 197,
    /// DIAGNOSTIC-ACCESS-PERMISSION
    DiagnosticAccessPermission                                             = 690,
    /// DIAGNOSTIC-AGING
    DiagnosticAging                                                        = 611,
    /// DIAGNOSTIC-AUTH-ROLE
    DiagnosticAuthRole                                                     = 1243,
    /// DIAGNOSTIC-AUTH-TRANSMIT-CERTIFICATE
    DiagnosticAuthTransmitCertificate                                      = 2926,
    /// DIAGNOSTIC-AUTH-TRANSMIT-CERTIFICATE-EVALUATION
    DiagnosticAuthTransmitCertificateEvaluation                            = 2623,
    /// DIAGNOSTIC-AUTH-TRANSMIT-CERTIFICATE-MAPPING
    DiagnosticAuthTransmitCertificateMapping                               = 826,
    /// DIAGNOSTIC-AUTHENTICATION
    DiagnosticAuthentication                                               = 2559,
    /// DIAGNOSTIC-AUTHENTICATION-CLASS
    DiagnosticAuthenticationClass                                          = 2356,
    /// DIAGNOSTIC-AUTHENTICATION-CONFIGURATION
    DiagnosticAuthenticationConfiguration                                  = 635,
    /// DIAGNOSTIC-AUTHENTICATION-INTERFACE
    DiagnosticAuthenticationInterface                                      = 438,
    /// DIAGNOSTIC-AUTHENTICATION-PORT-MAPPING
    DiagnosticAuthenticationPortMapping                                    = 2793,
    /// DIAGNOSTIC-CAPABILITY-ELEMENT
    DiagnosticCapabilityElement                                            = 2473,
    /// DIAGNOSTIC-CLEAR-CONDITION
    DiagnosticClearCondition                                               = 1849,
    /// DIAGNOSTIC-CLEAR-CONDITION-GROUP
    DiagnosticClearConditionGroup                                          = 61,
    /// DIAGNOSTIC-CLEAR-CONDITION-NEEDS
    DiagnosticClearConditionNeeds                                          = 2500,
    /// DIAGNOSTIC-CLEAR-CONDITION-PORT-MAPPING
    DiagnosticClearConditionPortMapping                                    = 1926,
    /// DIAGNOSTIC-CLEAR-DIAGNOSTIC-INFORMATION
    DiagnosticClearDiagnosticInformation                                   = 1436,
    /// DIAGNOSTIC-CLEAR-DIAGNOSTIC-INFORMATION-CLASS
    DiagnosticClearDiagnosticInformationClass                              = 319,
    /// DIAGNOSTIC-CLEAR-RESET-EMISSION-RELATED-INFO
    DiagnosticClearResetEmissionRelatedInfo                                = 1327,
    /// DIAGNOSTIC-CLEAR-RESET-EMISSION-RELATED-INFO-CLASS
    DiagnosticClearResetEmissionRelatedInfoClass                           = 1049,
    /// DIAGNOSTIC-COM-CONTROL
    DiagnosticComControl                                                   = 1617,
    /// DIAGNOSTIC-COM-CONTROL-CLASS
    DiagnosticComControlClass                                              = 2686,
    /// DIAGNOSTIC-COM-CONTROL-INTERFACE
    DiagnosticComControlInterface                                          = 1447,
    /// DIAGNOSTIC-COMMON-ELEMENT
    DiagnosticCommonElement                                                = 1235,
    /// DIAGNOSTIC-COMMUNICATION-MANAGER
    DiagnosticCommunicationManager                                         = 890,
    /// DIAGNOSTIC-COMMUNICATION-MANAGER-NEEDS
    DiagnosticCommunicationManagerNeeds                                    = 1517,
    /// DIAGNOSTIC-COMPONENT-NEEDS
    DiagnosticComponentNeeds                                               = 1618,
    /// DIAGNOSTIC-CONDITION
    DiagnosticCondition                                                    = 1965,
    /// DIAGNOSTIC-CONDITION-GROUP
    DiagnosticConditionGroup                                               = 796,
    /// DIAGNOSTIC-CONDITION-INTERFACE
    DiagnosticConditionInterface                                           = 1094,
    /// DIAGNOSTIC-CONNECTED-INDICATOR
    DiagnosticConnectedIndicator                                           = 1206,
    /// DIAGNOSTIC-CONNECTION
    DiagnosticConnection                                                   = 879,
    /// DIAGNOSTIC-CONTRIBUTION-SET
    DiagnosticContributionSet                                              = 1507,
    /// DIAGNOSTIC-CONTROL-DTC-SETTING
    DiagnosticControlDtcSetting                                            = 2299,
    /// DIAGNOSTIC-CONTROL-DTC-SETTING-CLASS
    DiagnosticControlDtcSettingClass                                       = 2675,
    /// DIAGNOSTIC-CONTROL-NEEDS
    DiagnosticControlNeeds                                                 = 1827,
    /// DIAGNOSTIC-CUSTOM-SERVICE-CLASS
    DiagnosticCustomServiceClass                                           = 2168,
    /// DIAGNOSTIC-CUSTOM-SERVICE-INSTANCE
    DiagnosticCustomServiceInstance                                        = 15,
    /// DIAGNOSTIC-DATA-BY-IDENTIFIER
    DiagnosticDataByIdentifier                                             = 2289,
    /// DIAGNOSTIC-DATA-ELEMENT
    DiagnosticDataElement                                                  = 2738,
    /// DIAGNOSTIC-DATA-ELEMENT-INTERFACE
    DiagnosticDataElementInterface                                         = 997,
    /// DIAGNOSTIC-DATA-IDENTIFIER
    DiagnosticDataIdentifier                                               = 861,
    /// DIAGNOSTIC-DATA-IDENTIFIER-GENERIC-INTERFACE
    DiagnosticDataIdentifierGenericInterface                               = 2562,
    /// DIAGNOSTIC-DATA-IDENTIFIER-INTERFACE
    DiagnosticDataIdentifierInterface                                      = 899,
    /// DIAGNOSTIC-DATA-IDENTIFIER-SET
    DiagnosticDataIdentifierSet                                            = 2780,
    /// DIAGNOSTIC-DATA-PORT-MAPPING
    DiagnosticDataPortMapping                                              = 106,
    /// DIAGNOSTIC-DATA-TRANSFER
    DiagnosticDataTransfer                                                 = 90,
    /// DIAGNOSTIC-DATA-TRANSFER-CLASS
    DiagnosticDataTransferClass                                            = 2141,
    /// DIAGNOSTIC-DE-AUTHENTICATION
    DiagnosticDeAuthentication                                             = 196,
    /// DIAGNOSTIC-DEBOUNCE-ALGORITHM-PROPS
    DiagnosticDebounceAlgorithmProps                                       = 2327,
    /// DIAGNOSTIC-DEM-PROVIDED-DATA-MAPPING
    DiagnosticDemProvidedDataMapping                                       = 2746,
    /// DIAGNOSTIC-DO-IP-ABSTRACT-CUSTOM-PAYLOAD-INTERFACE
    DiagnosticDoIpAbstractCustomPayloadInterface                           = 1150,
    /// DIAGNOSTIC-DO-IP-ACTIVATION-LINE-INTERFACE
    DiagnosticDoIpActivationLineInterface                                  = 1100,
    /// DIAGNOSTIC-DO-IP-ACTIVATION-LINE-PORT-MAPPING
    DiagnosticDoIpActivationLinePortMapping                                = 540,
    /// DIAGNOSTIC-DO-IP-CUSTOM-PAYLOAD-ABSTRACT-PORT-MAPPING
    DiagnosticDoIpCustomPayloadAbstractPortMapping                         = 60,
    /// DIAGNOSTIC-DO-IP-CUSTOM-PAYLOAD-RX-INTERFACE
    DiagnosticDoIpCustomPayloadRxInterface                                 = 282,
    /// DIAGNOSTIC-DO-IP-CUSTOM-PAYLOAD-RX-PORT-MAPPING
    DiagnosticDoIpCustomPayloadRxPortMapping                               = 275,
    /// DIAGNOSTIC-DO-IP-CUSTOM-PAYLOAD-TX-INTERFACE
    DiagnosticDoIpCustomPayloadTxInterface                                 = 999,
    /// DIAGNOSTIC-DO-IP-CUSTOM-PAYLOAD-TX-PORT-MAPPING
    DiagnosticDoIpCustomPayloadTxPortMapping                               = 1605,
    /// DIAGNOSTIC-DO-IP-ENTITY-IDENTIFICATION-INTERFACE
    DiagnosticDoIpEntityIdentificationInterface                            = 2201,
    /// DIAGNOSTIC-DO-IP-ENTITY-IDENTIFICATION-PORT-MAPPING
    DiagnosticDoIpEntityIdentificationPortMapping                          = 1272,
    /// DIAGNOSTIC-DO-IP-GROUP-IDENTIFICATION-INTERFACE
    DiagnosticDoIpGroupIdentificationInterface                             = 1185,
    /// DIAGNOSTIC-DO-IP-GROUP-IDENTIFICATION-PORT-MAPPING
    DiagnosticDoIpGroupIdentificationPortMapping                           = 370,
    /// DIAGNOSTIC-DO-IP-POWER-MODE-INTERFACE
    DiagnosticDoIpPowerModeInterface                                       = 931,
    /// DIAGNOSTIC-DO-IP-POWER-MODE-PORT-MAPPING
    DiagnosticDoIpPowerModePortMapping                                     = 1297,
    /// DIAGNOSTIC-DO-IP-TRIGGER-VEHICLE-ANNOUNCEMENT-INTERFACE
    DiagnosticDoIpTriggerVehicleAnnouncementInterface                      = 550,
    /// DIAGNOSTIC-DO-IP-TRIGGER-VEHICLE-ANNOUNCEMENT-PORT-MAPPING
    DiagnosticDoIpTriggerVehicleAnnouncementPortMapping                    = 28,
    /// DIAGNOSTIC-DOWNLOAD-INTERFACE
    DiagnosticDownloadInterface                                            = 1133,
    /// DIAGNOSTIC-DTC-INFORMATION-INTERFACE
    DiagnosticDtcInformationInterface                                      = 1114,
    /// DIAGNOSTIC-DYNAMIC-DATA-IDENTIFIER
    DiagnosticDynamicDataIdentifier                                        = 240,
    /// DIAGNOSTIC-DYNAMICALLY-DEFINE-DATA-IDENTIFIER
    DiagnosticDynamicallyDefineDataIdentifier                              = 2688,
    /// DIAGNOSTIC-DYNAMICALLY-DEFINE-DATA-IDENTIFIER-CLASS
    DiagnosticDynamicallyDefineDataIdentifierClass                         = 2261,
    /// DIAGNOSTIC-ECU-INSTANCE-PROPS
    DiagnosticEcuInstanceProps                                             = 1783,
    /// DIAGNOSTIC-ECU-RESET
    DiagnosticEcuReset                                                     = 2234,
    /// DIAGNOSTIC-ECU-RESET-CLASS
    DiagnosticEcuResetClass                                                = 896,
    /// DIAGNOSTIC-ECU-RESET-INTERFACE
    DiagnosticEcuResetInterface                                            = 2612,
    /// DIAGNOSTIC-EDR-DATA-PROVIDER-MAPPING
    DiagnosticEdrDataProviderMapping                                       = 700,
    /// DIAGNOSTIC-EDR-SENDER-PORT-MAPPING
    DiagnosticEdrSenderPortMapping                                         = 2455,
    /// DIAGNOSTIC-EDR-SERVER-PORT-MAPPING
    DiagnosticEdrServerPortMapping                                         = 2032,
    /// DIAGNOSTIC-ENABLE-CONDITION
    DiagnosticEnableCondition                                              = 729,
    /// DIAGNOSTIC-ENABLE-CONDITION-GROUP
    DiagnosticEnableConditionGroup                                         = 2288,
    /// DIAGNOSTIC-ENABLE-CONDITION-NEEDS
    DiagnosticEnableConditionNeeds                                         = 1430,
    /// DIAGNOSTIC-ENABLE-CONDITION-PORT-MAPPING
    DiagnosticEnableConditionPortMapping                                   = 2003,
    /// DIAGNOSTIC-ENV-BSW-MODE-ELEMENT
    DiagnosticEnvBswModeElement                                            = 1463,
    /// DIAGNOSTIC-ENV-MODE-ELEMENT
    DiagnosticEnvModeElement                                               = 1449,
    /// DIAGNOSTIC-ENV-SWC-MODE-ELEMENT
    DiagnosticEnvSwcModeElement                                            = 518,
    /// DIAGNOSTIC-ENVIRONMENTAL-CONDITION
    DiagnosticEnvironmentalCondition                                       = 2229,
    /// DIAGNOSTIC-EVENT
    DiagnosticEvent                                                        = 1970,
    /// DIAGNOSTIC-EVENT-INFO-NEEDS
    DiagnosticEventInfoNeeds                                               = 1892,
    /// DIAGNOSTIC-EVENT-INTERFACE
    DiagnosticEventInterface                                               = 1597,
    /// DIAGNOSTIC-EVENT-MANAGER
    DiagnosticEventManager                                                 = 1131,
    /// DIAGNOSTIC-EVENT-MANAGER-NEEDS
    DiagnosticEventManagerNeeds                                            = 2143,
    /// DIAGNOSTIC-EVENT-NEEDS
    DiagnosticEventNeeds                                                   = 189,
    /// DIAGNOSTIC-EVENT-PORT-MAPPING
    DiagnosticEventPortMapping                                             = 1856,
    /// DIAGNOSTIC-EVENT-TO-DEBOUNCE-ALGORITHM-MAPPING
    DiagnosticEventToDebounceAlgorithmMapping                              = 769,
    /// DIAGNOSTIC-EVENT-TO-ENABLE-CONDITION-GROUP-MAPPING
    DiagnosticEventToEnableConditionGroupMapping                           = 2846,
    /// DIAGNOSTIC-EVENT-TO-OPERATION-CYCLE-MAPPING
    DiagnosticEventToOperationCycleMapping                                 = 1947,
    /// DIAGNOSTIC-EVENT-TO-SECURITY-EVENT-MAPPING
    DiagnosticEventToSecurityEventMapping                                  = 1318,
    /// DIAGNOSTIC-EVENT-TO-STORAGE-CONDITION-GROUP-MAPPING
    DiagnosticEventToStorageConditionGroupMapping                          = 1348,
    /// DIAGNOSTIC-EVENT-TO-TROUBLE-CODE-J-1939-MAPPING
    DiagnosticEventToTroubleCodeJ1939Mapping                               = 1641,
    /// DIAGNOSTIC-EVENT-TO-TROUBLE-CODE-UDS-MAPPING
    DiagnosticEventToTroubleCodeUdsMapping                                 = 1810,
    /// DIAGNOSTIC-EXTENDED-DATA-RECORD
    DiagnosticExtendedDataRecord                                           = 329,
    /// DIAGNOSTIC-EXTENDED-DATA-RECORD-CLIENT-PORT-MAPPING
    DiagnosticExtendedDataRecordClientPortMapping                          = 2407,
    /// DIAGNOSTIC-EXTENDED-DATA-RECORD-ELEMENT
    DiagnosticExtendedDataRecordElement                                    = 808,
    /// DIAGNOSTIC-EXTENDED-DATA-RECORD-INTERFACE
    DiagnosticExtendedDataRecordInterface                                  = 413,
    /// DIAGNOSTIC-EXTENDED-DATA-RECORD-NEEDS
    DiagnosticExtendedDataRecordNeeds                                      = 2082,
    /// DIAGNOSTIC-EXTERNAL-AUTHENTICATION-INTERFACE
    DiagnosticExternalAuthenticationInterface                              = 2929,
    /// DIAGNOSTIC-EXTERNAL-AUTHENTICATION-PORT-MAPPING
    DiagnosticExternalAuthenticationPortMapping                            = 2075,
    /// DIAGNOSTIC-FIM-ALIAS-EVENT
    DiagnosticFimAliasEvent                                                = 1994,
    /// DIAGNOSTIC-FIM-ALIAS-EVENT-GROUP
    DiagnosticFimAliasEventGroup                                           = 2670,
    /// DIAGNOSTIC-FIM-ALIAS-EVENT-GROUP-MAPPING
    DiagnosticFimAliasEventGroupMapping                                    = 389,
    /// DIAGNOSTIC-FIM-ALIAS-EVENT-MAPPING
    DiagnosticFimAliasEventMapping                                         = 440,
    /// DIAGNOSTIC-FIM-EVENT-GROUP
    DiagnosticFimEventGroup                                                = 1039,
    /// DIAGNOSTIC-FIM-FUNCTION-MAPPING
    DiagnosticFimFunctionMapping                                           = 1462,
    /// DIAGNOSTIC-FREEZE-FRAME
    DiagnosticFreezeFrame                                                  = 1887,
    /// DIAGNOSTIC-FUNCTION-IDENTIFIER
    DiagnosticFunctionIdentifier                                           = 144,
    /// DIAGNOSTIC-FUNCTION-IDENTIFIER-INHIBIT
    DiagnosticFunctionIdentifierInhibit                                    = 2786,
    /// DIAGNOSTIC-FUNCTION-INHIBIT-SOURCE
    DiagnosticFunctionInhibitSource                                        = 120,
    /// DIAGNOSTIC-GENERIC-UDS-INTERFACE
    DiagnosticGenericUdsInterface                                          = 2437,
    /// DIAGNOSTIC-GENERIC-UDS-NEEDS
    DiagnosticGenericUdsNeeds                                              = 977,
    /// DIAGNOSTIC-GENERIC-UDS-PORT-MAPPING
    DiagnosticGenericUdsPortMapping                                        = 220,
    /// DIAGNOSTIC-INDICATOR
    DiagnosticIndicator                                                    = 1909,
    /// DIAGNOSTIC-INDICATOR-INTERFACE
    DiagnosticIndicatorInterface                                           = 1788,
    /// DIAGNOSTIC-INDICATOR-NEEDS
    DiagnosticIndicatorNeeds                                               = 425,
    /// DIAGNOSTIC-INDICATOR-PORT-MAPPING
    DiagnosticIndicatorPortMapping                                         = 45,
    /// DIAGNOSTIC-INFO-TYPE
    DiagnosticInfoType                                                     = 348,
    /// DIAGNOSTIC-INHIBIT-SOURCE-EVENT-MAPPING
    DiagnosticInhibitSourceEventMapping                                    = 1170,
    /// DIAGNOSTIC-INPUT-OUTPUT-CONTROL-GENERIC-INTERFACE
    DiagnosticInputOutputControlGenericInterface                           = 356,
    /// DIAGNOSTIC-INPUT-OUTPUT-CONTROL-INTERFACE
    DiagnosticInputOutputControlInterface                                  = 2750,
    /// DIAGNOSTIC-INPUT-OUTPUT-CONTROL-PORT-MAPPING
    DiagnosticInputOutputControlPortMapping                                = 130,
    /// DIAGNOSTIC-IO-CONTROL
    DiagnosticIoControl                                                    = 884,
    /// DIAGNOSTIC-IO-CONTROL-CLASS
    DiagnosticIoControlClass                                               = 829,
    /// DIAGNOSTIC-IO-CONTROL-NEEDS
    DiagnosticIoControlNeeds                                               = 1461,
    /// DIAGNOSTIC-IUMPR
    DiagnosticIumpr                                                        = 219,
    /// DIAGNOSTIC-IUMPR-DENOMINATOR-GROUP
    DiagnosticIumprDenominatorGroup                                        = 641,
    /// DIAGNOSTIC-IUMPR-GROUP
    DiagnosticIumprGroup                                                   = 1694,
    /// DIAGNOSTIC-IUMPR-TO-FUNCTION-IDENTIFIER-MAPPING
    DiagnosticIumprToFunctionIdentifierMapping                             = 1775,
    /// DIAGNOSTIC-J-1939-EXPANDED-FREEZE-FRAME
    DiagnosticJ1939ExpandedFreezeFrame                                     = 978,
    /// DIAGNOSTIC-J-1939-FREEZE-FRAME
    DiagnosticJ1939FreezeFrame                                             = 2136,
    /// DIAGNOSTIC-J-1939-NODE
    DiagnosticJ1939Node                                                    = 1630,
    /// DIAGNOSTIC-J-1939-SPN
    DiagnosticJ1939Spn                                                     = 468,
    /// DIAGNOSTIC-J-1939-SPN-MAPPING
    DiagnosticJ1939SpnMapping                                              = 2104,
    /// DIAGNOSTIC-J-1939-SW-MAPPING
    DiagnosticJ1939SwMapping                                               = 1031,
    /// DIAGNOSTIC-LOG-AND-TRACE
    DiagnosticLogAndTrace                                                  = 702,
    /// DIAGNOSTIC-MAPPING
    DiagnosticMapping                                                      = 1825,
    /// DIAGNOSTIC-MASTER-TO-SLAVE-EVENT-MAPPING
    DiagnosticMasterToSlaveEventMapping                                    = 2895,
    /// DIAGNOSTIC-MASTER-TO-SLAVE-EVENT-MAPPING-SET
    DiagnosticMasterToSlaveEventMappingSet                                 = 2030,
    /// DIAGNOSTIC-MEASUREMENT-IDENTIFIER
    DiagnosticMeasurementIdentifier                                        = 75,
    /// DIAGNOSTIC-MEMORY-ADDRESSABLE-RANGE-ACCESS
    DiagnosticMemoryAddressableRangeAccess                                 = 1715,
    /// DIAGNOSTIC-MEMORY-BY-ADDRESS
    DiagnosticMemoryByAddress                                              = 2244,
    /// DIAGNOSTIC-MEMORY-DESTINATION
    DiagnosticMemoryDestination                                            = 1805,
    /// DIAGNOSTIC-MEMORY-DESTINATION-MIRROR
    DiagnosticMemoryDestinationMirror                                      = 1052,
    /// DIAGNOSTIC-MEMORY-DESTINATION-PORT-MAPPING
    DiagnosticMemoryDestinationPortMapping                                 = 1450,
    /// DIAGNOSTIC-MEMORY-DESTINATION-PRIMARY
    DiagnosticMemoryDestinationPrimary                                     = 1826,
    /// DIAGNOSTIC-MEMORY-DESTINATION-USER-DEFINED
    DiagnosticMemoryDestinationUserDefined                                 = 1034,
    /// DIAGNOSTIC-MEMORY-IDENTIFIER
    DiagnosticMemoryIdentifier                                             = 2824,
    /// DIAGNOSTIC-MONITOR-INTERFACE
    DiagnosticMonitorInterface                                             = 586,
    /// DIAGNOSTIC-MONITOR-PORT-MAPPING
    DiagnosticMonitorPortMapping                                           = 1877,
    /// DIAGNOSTIC-MULTIPLE-CONDITION-INTERFACE
    DiagnosticMultipleConditionInterface                                   = 1255,
    /// DIAGNOSTIC-MULTIPLE-CONDITION-PORT-MAPPING
    DiagnosticMultipleConditionPortMapping                                 = 1080,
    /// DIAGNOSTIC-MULTIPLE-EVENT-INTERFACE
    DiagnosticMultipleEventInterface                                       = 1773,
    /// DIAGNOSTIC-MULTIPLE-EVENT-PORT-MAPPING
    DiagnosticMultipleEventPortMapping                                     = 2948,
    /// DIAGNOSTIC-MULTIPLE-MONITOR-INTERFACE
    DiagnosticMultipleMonitorInterface                                     = 1090,
    /// DIAGNOSTIC-MULTIPLE-MONITOR-PORT-MAPPING
    DiagnosticMultipleMonitorPortMapping                                   = 1399,
    /// DIAGNOSTIC-MULTIPLE-RESOURCE-INTERFACE
    DiagnosticMultipleResourceInterface                                    = 803,
    /// DIAGNOSTIC-MULTIPLE-RESOURCE-PORT-MAPPING
    DiagnosticMultipleResourcePortMapping                                  = 91,
    /// DIAGNOSTIC-OPERATION-CYCLE
    DiagnosticOperationCycle                                               = 734,
    /// DIAGNOSTIC-OPERATION-CYCLE-INTERFACE
    DiagnosticOperationCycleInterface                                      = 2890,
    /// DIAGNOSTIC-OPERATION-CYCLE-NEEDS
    DiagnosticOperationCycleNeeds                                          = 18,
    /// DIAGNOSTIC-OPERATION-CYCLE-PORT-MAPPING
    DiagnosticOperationCyclePortMapping                                    = 2166,
    /// DIAGNOSTIC-PARAMETER-ELEMENT
    DiagnosticParameterElement                                             = 1423,
    /// DIAGNOSTIC-PARAMETER-IDENT
    DiagnosticParameterIdent                                               = 2548,
    /// DIAGNOSTIC-PARAMETER-IDENTIFIER
    DiagnosticParameterIdentifier                                          = 1477,
    /// DIAGNOSTIC-PORT-INTERFACE
    DiagnosticPortInterface                                                = 939,
    /// DIAGNOSTIC-POWERTRAIN-FREEZE-FRAME
    DiagnosticPowertrainFreezeFrame                                        = 2233,
    /// DIAGNOSTIC-PROOF-OF-OWNERSHIP
    DiagnosticProofOfOwnership                                             = 2763,
    /// DIAGNOSTIC-PROTOCOL
    DiagnosticProtocol                                                     = 1862,
    /// DIAGNOSTIC-PROVIDED-DATA-MAPPING
    DiagnosticProvidedDataMapping                                          = 386,
    /// DIAGNOSTIC-READ-DATA-BY-IDENTIFIER
    DiagnosticReadDataByIdentifier                                         = 1520,
    /// DIAGNOSTIC-READ-DATA-BY-IDENTIFIER-CLASS
    DiagnosticReadDataByIdentifierClass                                    = 1714,
    /// DIAGNOSTIC-READ-DATA-BY-PERIODIC-ID
    DiagnosticReadDataByPeriodicId                                         = 340,
    /// DIAGNOSTIC-READ-DATA-BY-PERIODIC-ID-CLASS
    DiagnosticReadDataByPeriodicIdClass                                    = 1478,
    /// DIAGNOSTIC-READ-DTC-INFORMATION
    DiagnosticReadDtcInformation                                           = 68,
    /// DIAGNOSTIC-READ-DTC-INFORMATION-CLASS
    DiagnosticReadDtcInformationClass                                      = 452,
    /// DIAGNOSTIC-READ-MEMORY-BY-ADDRESS
    DiagnosticReadMemoryByAddress                                          = 753,
    /// DIAGNOSTIC-READ-MEMORY-BY-ADDRESS-CLASS
    DiagnosticReadMemoryByAddressClass                                     = 1171,
    /// DIAGNOSTIC-READ-SCALING-DATA-BY-IDENTIFIER
    DiagnosticReadScalingDataByIdentifier                                  = 1830,
    /// DIAGNOSTIC-READ-SCALING-DATA-BY-IDENTIFIER-CLASS
    DiagnosticReadScalingDataByIdentifierClass                             = 1486,
    /// DIAGNOSTIC-REQUEST-CONTROL-OF-ON-BOARD-DEVICE
    DiagnosticRequestControlOfOnBoardDevice                                = 594,
    /// DIAGNOSTIC-REQUEST-CONTROL-OF-ON-BOARD-DEVICE-CLASS
    DiagnosticRequestControlOfOnBoardDeviceClass                           = 202,
    /// DIAGNOSTIC-REQUEST-CURRENT-POWERTRAIN-DATA
    DiagnosticRequestCurrentPowertrainData                                 = 2574,
    /// DIAGNOSTIC-REQUEST-CURRENT-POWERTRAIN-DATA-CLASS
    DiagnosticRequestCurrentPowertrainDataClass                            = 2498,
    /// DIAGNOSTIC-REQUEST-DOWNLOAD
    DiagnosticRequestDownload                                              = 1016,
    /// DIAGNOSTIC-REQUEST-DOWNLOAD-CLASS
    DiagnosticRequestDownloadClass                                         = 1557,
    /// DIAGNOSTIC-REQUEST-EMISSION-RELATED-DTC
    DiagnosticRequestEmissionRelatedDtc                                    = 145,
    /// DIAGNOSTIC-REQUEST-EMISSION-RELATED-DTC-CLASS
    DiagnosticRequestEmissionRelatedDtcClass                               = 49,
    /// DIAGNOSTIC-REQUEST-EMISSION-RELATED-DTC-PERMANENT-STATUS
    DiagnosticRequestEmissionRelatedDtcPermanentStatus                     = 2324,
    /// DIAGNOSTIC-REQUEST-EMISSION-RELATED-DTC-PERMANENT-STATUS-CLASS
    DiagnosticRequestEmissionRelatedDtcPermanentStatusClass                = 1173,
    /// DIAGNOSTIC-REQUEST-FILE-TRANSFER
    DiagnosticRequestFileTransfer                                          = 2181,
    /// DIAGNOSTIC-REQUEST-FILE-TRANSFER-CLASS
    DiagnosticRequestFileTransferClass                                     = 1374,
    /// DIAGNOSTIC-REQUEST-FILE-TRANSFER-INTERFACE
    DiagnosticRequestFileTransferInterface                                 = 1749,
    /// DIAGNOSTIC-REQUEST-FILE-TRANSFER-NEEDS
    DiagnosticRequestFileTransferNeeds                                     = 231,
    /// DIAGNOSTIC-REQUEST-ON-BOARD-MONITORING-TEST-RESULTS
    DiagnosticRequestOnBoardMonitoringTestResults                          = 1214,
    /// DIAGNOSTIC-REQUEST-ON-BOARD-MONITORING-TEST-RESULTS-CLASS
    DiagnosticRequestOnBoardMonitoringTestResultsClass                     = 2514,
    /// DIAGNOSTIC-REQUEST-POWERTRAIN-FREEZE-FRAME-DATA
    DiagnosticRequestPowertrainFreezeFrameData                             = 2719,
    /// DIAGNOSTIC-REQUEST-POWERTRAIN-FREEZE-FRAME-DATA-CLASS
    DiagnosticRequestPowertrainFreezeFrameDataClass                        = 974,
    /// DIAGNOSTIC-REQUEST-ROUTINE-RESULTS
    DiagnosticRequestRoutineResults                                        = 397,
    /// DIAGNOSTIC-REQUEST-UPLOAD
    DiagnosticRequestUpload                                                = 290,
    /// DIAGNOSTIC-REQUEST-UPLOAD-CLASS
    DiagnosticRequestUploadClass                                           = 2485,
    /// DIAGNOSTIC-REQUEST-VEHICLE-INFO
    DiagnosticRequestVehicleInfo                                           = 198,
    /// DIAGNOSTIC-REQUEST-VEHICLE-INFO-CLASS
    DiagnosticRequestVehicleInfoClass                                      = 1857,
    /// DIAGNOSTIC-RESPONSE-ON-EVENT
    DiagnosticResponseOnEvent                                              = 2582,
    /// DIAGNOSTIC-RESPONSE-ON-EVENT-CLASS
    DiagnosticResponseOnEventClass                                         = 1691,
    /// DIAGNOSTIC-RESPONSE-ON-EVENT-NEEDS
    DiagnosticResponseOnEventNeeds                                         = 2753,
    /// DIAGNOSTIC-ROUTINE
    DiagnosticRoutine                                                      = 2837,
    /// DIAGNOSTIC-ROUTINE-CONTROL
    DiagnosticRoutineControl                                               = 2878,
    /// DIAGNOSTIC-ROUTINE-CONTROL-CLASS
    DiagnosticRoutineControlClass                                          = 64,
    /// DIAGNOSTIC-ROUTINE-GENERIC-INTERFACE
    DiagnosticRoutineGenericInterface                                      = 1848,
    /// DIAGNOSTIC-ROUTINE-INTERFACE
    DiagnosticRoutineInterface                                             = 1244,
    /// DIAGNOSTIC-ROUTINE-NEEDS
    DiagnosticRoutineNeeds                                                 = 1519,
    /// DIAGNOSTIC-ROUTINE-SUBFUNCTION
    DiagnosticRoutineSubfunction                                           = 1948,
    /// DIAGNOSTIC-SECURE-CODING-MAPPING
    DiagnosticSecureCodingMapping                                          = 2765,
    /// DIAGNOSTIC-SECURITY-ACCESS
    DiagnosticSecurityAccess                                               = 2154,
    /// DIAGNOSTIC-SECURITY-ACCESS-CLASS
    DiagnosticSecurityAccessClass                                          = 2897,
    /// DIAGNOSTIC-SECURITY-EVENT-REPORTING-MODE-MAPPING
    DiagnosticSecurityEventReportingModeMapping                            = 1307,
    /// DIAGNOSTIC-SECURITY-LEVEL
    DiagnosticSecurityLevel                                                = 372,
    /// DIAGNOSTIC-SECURITY-LEVEL-INTERFACE
    DiagnosticSecurityLevelInterface                                       = 1625,
    /// DIAGNOSTIC-SECURITY-LEVEL-PORT-MAPPING
    DiagnosticSecurityLevelPortMapping                                     = 1405,
    /// DIAGNOSTIC-SERVICE-CLASS
    DiagnosticServiceClass                                                 = 2955,
    /// DIAGNOSTIC-SERVICE-DATA-IDENTIFIER-MAPPING
    DiagnosticServiceDataIdentifierMapping                                 = 1543,
    /// DIAGNOSTIC-SERVICE-DATA-IDENTIFIER-PORT-MAPPING
    DiagnosticServiceDataIdentifierPortMapping                             = 710,
    /// DIAGNOSTIC-SERVICE-DATA-MAPPING
    DiagnosticServiceDataMapping                                           = 2351,
    /// DIAGNOSTIC-SERVICE-GENERIC-MAPPING
    DiagnosticServiceGenericMapping                                        = 1997,
    /// DIAGNOSTIC-SERVICE-INSTANCE
    DiagnosticServiceInstance                                              = 2063,
    /// DIAGNOSTIC-SERVICE-SW-MAPPING
    DiagnosticServiceSwMapping                                             = 1951,
    /// DIAGNOSTIC-SERVICE-TABLE
    DiagnosticServiceTable                                                 = 2357,
    /// DIAGNOSTIC-SERVICE-VALIDATION-INTERFACE
    DiagnosticServiceValidationInterface                                   = 2081,
    /// DIAGNOSTIC-SERVICE-VALIDATION-MAPPING
    DiagnosticServiceValidationMapping                                     = 1977,
    /// DIAGNOSTIC-SESSION
    DiagnosticSession                                                      = 1899,
    /// DIAGNOSTIC-SESSION-CONTROL
    DiagnosticSessionControl                                               = 2646,
    /// DIAGNOSTIC-SESSION-CONTROL-CLASS
    DiagnosticSessionControlClass                                          = 1918,
    /// DIAGNOSTIC-SOFTWARE-CLUSTER-PROPS
    DiagnosticSoftwareClusterProps                                         = 2339,
    /// DIAGNOSTIC-SOVD-ARRAY-CONTENT-ELEMENT
    DiagnosticSovdArrayContentElement                                      = 214,
    /// DIAGNOSTIC-SOVD-AUTHORIZATION-INTERFACE
    DiagnosticSovdAuthorizationInterface                                   = 2287,
    /// DIAGNOSTIC-SOVD-AUTHORIZATION-PORT-MAPPING
    DiagnosticSovdAuthorizationPortMapping                                 = 2759,
    /// DIAGNOSTIC-SOVD-BULK-DATA
    DiagnosticSovdBulkData                                                 = 1791,
    /// DIAGNOSTIC-SOVD-BULK-DATA-INTERFACE
    DiagnosticSovdBulkDataInterface                                        = 239,
    /// DIAGNOSTIC-SOVD-BULK-DATA-PORT-MAPPING
    DiagnosticSovdBulkDataPortMapping                                      = 201,
    /// DIAGNOSTIC-SOVD-COMPOSITE-CONTENT-ELEMENT
    DiagnosticSovdCompositeContentElement                                  = 552,
    /// DIAGNOSTIC-SOVD-CONFIG-CONTENT-MAPPING
    DiagnosticSovdConfigContentMapping                                     = 474,
    /// DIAGNOSTIC-SOVD-CONFIGURATION
    DiagnosticSovdConfiguration                                            = 2177,
    /// DIAGNOSTIC-SOVD-CONFIGURATION-BULK-DATA
    DiagnosticSovdConfigurationBulkData                                    = 1027,
    /// DIAGNOSTIC-SOVD-CONFIGURATION-DATA-IDENTIFIER-MAPPING
    DiagnosticSovdConfigurationDataIdentifierMapping                       = 2112,
    /// DIAGNOSTIC-SOVD-CONFIGURATION-INTERFACE
    DiagnosticSovdConfigurationInterface                                   = 856,
    /// DIAGNOSTIC-SOVD-CONFIGURATION-PARAMETER
    DiagnosticSovdConfigurationParameter                                   = 2414,
    /// DIAGNOSTIC-SOVD-CONFIGURATION-PORT-MAPPING
    DiagnosticSovdConfigurationPortMapping                                 = 412,
    /// DIAGNOSTIC-SOVD-CONTENT
    DiagnosticSovdContent                                                  = 1063,
    /// DIAGNOSTIC-SOVD-CONTENT-ELEMENT
    DiagnosticSovdContentElement                                           = 2901,
    /// DIAGNOSTIC-SOVD-CONTENT-ELEMENT-INTERFACE
    DiagnosticSovdContentElementInterface                                  = 2409,
    /// DIAGNOSTIC-SOVD-CONTENT-GROUP
    DiagnosticSovdContentGroup                                             = 1986,
    /// DIAGNOSTIC-SOVD-CONTENT-INTERFACE
    DiagnosticSovdContentInterface                                         = 2061,
    /// DIAGNOSTIC-SOVD-CONTENT-PORT-MAPPING
    DiagnosticSovdContentPortMapping                                       = 2709,
    /// DIAGNOSTIC-SOVD-DATA
    DiagnosticSovdData                                                     = 1584,
    /// DIAGNOSTIC-SOVD-DATA-CATEGORY
    DiagnosticSovdDataCategory                                             = 116,
    /// DIAGNOSTIC-SOVD-FAULT-MEMORY-ACCESS
    DiagnosticSovdFaultMemoryAccess                                        = 1396,
    /// DIAGNOSTIC-SOVD-GROUP
    DiagnosticSovdGroup                                                    = 0,
    /// DIAGNOSTIC-SOVD-LOCK
    DiagnosticSovdLock                                                     = 2742,
    /// DIAGNOSTIC-SOVD-LOG
    DiagnosticSovdLog                                                      = 2190,
    /// DIAGNOSTIC-SOVD-METHOD
    DiagnosticSovdMethod                                                   = 222,
    /// DIAGNOSTIC-SOVD-METHOD-PRIMITIVE
    DiagnosticSovdMethodPrimitive                                          = 2210,
    /// DIAGNOSTIC-SOVD-OPERATION
    DiagnosticSovdOperation                                                = 2630,
    /// DIAGNOSTIC-SOVD-OPERATION-INTERFACE
    DiagnosticSovdOperationInterface                                       = 1305,
    /// DIAGNOSTIC-SOVD-OPERATION-PORT-MAPPING
    DiagnosticSovdOperationPortMapping                                     = 1204,
    /// DIAGNOSTIC-SOVD-PORT-INTERFACE
    DiagnosticSovdPortInterface                                            = 2228,
    /// DIAGNOSTIC-SOVD-PRIMITIVE-CONTENT-ELEMENT
    DiagnosticSovdPrimitiveContentElement                                  = 1839,
    /// DIAGNOSTIC-SOVD-PROXIMITY-CHALLENGE-INTERFACE
    DiagnosticSovdProximityChallengeInterface                              = 2519,
    /// DIAGNOSTIC-SOVD-PROXIMITY-CHALLENGE-PORT-MAPPING
    DiagnosticSovdProximityChallengePortMapping                            = 1352,
    /// DIAGNOSTIC-SOVD-RECORD-CONTENT-ELEMENT
    DiagnosticSovdRecordContentElement                                     = 2758,
    /// DIAGNOSTIC-SOVD-SERVICE-INSTANCE
    DiagnosticSovdServiceInstance                                          = 2815,
    /// DIAGNOSTIC-SOVD-SERVICE-VALIDATION-INTERFACE
    DiagnosticSovdServiceValidationInterface                               = 1223,
    /// DIAGNOSTIC-SOVD-SERVICE-VALIDATION-PORT-MAPPING
    DiagnosticSovdServiceValidationPortMapping                             = 2583,
    /// DIAGNOSTIC-SOVD-UPDATE
    DiagnosticSovdUpdate                                                   = 83,
    /// DIAGNOSTIC-SOVD-UPDATE-INTERFACE
    DiagnosticSovdUpdateInterface                                          = 2005,
    /// DIAGNOSTIC-SOVD-UPDATE-PORT-MAPPING
    DiagnosticSovdUpdatePortMapping                                        = 349,
    /// DIAGNOSTIC-START-ROUTINE
    DiagnosticStartRoutine                                                 = 660,
    /// DIAGNOSTIC-STOP-ROUTINE
    DiagnosticStopRoutine                                                  = 1875,
    /// DIAGNOSTIC-STORAGE-CONDITION
    DiagnosticStorageCondition                                             = 1350,
    /// DIAGNOSTIC-STORAGE-CONDITION-GROUP
    DiagnosticStorageConditionGroup                                        = 525,
    /// DIAGNOSTIC-STORAGE-CONDITION-NEEDS
    DiagnosticStorageConditionNeeds                                        = 2672,
    /// DIAGNOSTIC-STORAGE-CONDITION-PORT-MAPPING
    DiagnosticStorageConditionPortMapping                                  = 933,
    /// DIAGNOSTIC-SW-MAPPING
    DiagnosticSwMapping                                                    = 2142,
    /// DIAGNOSTIC-TEST-RESULT
    DiagnosticTestResult                                                   = 1139,
    /// DIAGNOSTIC-TEST-ROUTINE-IDENTIFIER
    DiagnosticTestRoutineIdentifier                                        = 371,
    /// DIAGNOSTIC-TRANSFER-EXIT
    DiagnosticTransferExit                                                 = 2669,
    /// DIAGNOSTIC-TRANSFER-EXIT-CLASS
    DiagnosticTransferExitClass                                            = 2370,
    /// DIAGNOSTIC-TRANSMIT-CERTIFICATE-INTERFACE
    DiagnosticTransmitCertificateInterface                                 = 2920,
    /// DIAGNOSTIC-TROUBLE-CODE
    DiagnosticTroubleCode                                                  = 1262,
    /// DIAGNOSTIC-TROUBLE-CODE-GROUP
    DiagnosticTroubleCodeGroup                                             = 1213,
    /// DIAGNOSTIC-TROUBLE-CODE-J-1939
    DiagnosticTroubleCodeJ1939                                             = 2165,
    /// DIAGNOSTIC-TROUBLE-CODE-OBD
    DiagnosticTroubleCodeObd                                               = 1873,
    /// DIAGNOSTIC-TROUBLE-CODE-PROPS
    DiagnosticTroubleCodeProps                                             = 2433,
    /// DIAGNOSTIC-TROUBLE-CODE-UDS
    DiagnosticTroubleCodeUds                                               = 686,
    /// DIAGNOSTIC-TROUBLE-CODE-UDS-TO-CLEAR-CONDITION-GROUP-MAPPING
    DiagnosticTroubleCodeUdsToClearConditionGroupMapping                   = 183,
    /// DIAGNOSTIC-TROUBLE-CODE-UDS-TO-TROUBLE-CODE-OBD-MAPPING
    DiagnosticTroubleCodeUdsToTroubleCodeObdMapping                        = 354,
    /// DIAGNOSTIC-UPLOAD-DOWNLOAD-NEEDS
    DiagnosticUploadDownloadNeeds                                          = 2105,
    /// DIAGNOSTIC-UPLOAD-DOWNLOAD-PORT-MAPPING
    DiagnosticUploadDownloadPortMapping                                    = 1705,
    /// DIAGNOSTIC-UPLOAD-INTERFACE
    DiagnosticUploadInterface                                              = 1645,
    /// DIAGNOSTIC-VALUE-NEEDS
    DiagnosticValueNeeds                                                   = 1325,
    /// DIAGNOSTIC-VERIFY-CERTIFICATE-BIDIRECTIONAL
    DiagnosticVerifyCertificateBidirectional                               = 2371,
    /// DIAGNOSTIC-VERIFY-CERTIFICATE-UNIDIRECTIONAL
    DiagnosticVerifyCertificateUnidirectional                              = 517,
    /// DIAGNOSTIC-WRITE-DATA-BY-IDENTIFIER
    DiagnosticWriteDataByIdentifier                                        = 2609,
    /// DIAGNOSTIC-WRITE-DATA-BY-IDENTIFIER-CLASS
    DiagnosticWriteDataByIdentifierClass                                   = 2257,
    /// DIAGNOSTIC-WRITE-MEMORY-BY-ADDRESS
    DiagnosticWriteMemoryByAddress                                         = 2874,
    /// DIAGNOSTIC-WRITE-MEMORY-BY-ADDRESS-CLASS
    DiagnosticWriteMemoryByAddressClass                                    = 2422,
    /// DIAGNOSTICS-COMMUNICATION-SECURITY-NEEDS
    DiagnosticsCommunicationSecurityNeeds                                  = 986,
    /// DISABLE
    Disable                                                                = 1246,
    /// DLNA
    Dlna                                                                   = 224,
    /// DLT-APPLICATION
    DltApplication                                                         = 355,
    /// DLT-APPLICATION-TO-PROCESS-MAPPING
    DltApplicationToProcessMapping                                         = 1647,
    /// DLT-ARGUMENT
    DltArgument                                                            = 2869,
    /// DLT-ARGUMENT-PROPS
    DltArgumentProps                                                       = 2494,
    /// DLT-ARGUMENT-PROPS-SET
    DltArgumentPropsSet                                                    = 1494,
    /// DLT-CONTEXT
    DltContext                                                             = 268,
    /// DLT-ECU
    DltEcu                                                                 = 252,
    /// DLT-LOG-CHANNEL
    DltLogChannel                                                          = 2674,
    /// DLT-LOG-CHANNEL-DESIGN
    DltLogChannelDesign                                                    = 687,
    /// DLT-LOG-CHANNEL-DESIGN-TO-PROCESS-DESIGN-MAPPING
    DltLogChannelDesignToProcessDesignMapping                              = 560,
    /// DLT-LOG-CHANNEL-TO-PROCESS-MAPPING
    DltLogChannelToProcessMapping                                          = 556,
    /// DLT-LOG-SINK
    DltLogSink                                                             = 1936,
    /// DLT-LOG-SINK-TO-PORT-PROTOTYPE-MAPPING
    DltLogSinkToPortPrototypeMapping                                       = 1689,
    /// DLT-MESSAGE
    DltMessage                                                             = 2741,
    /// DLT-MESSAGE-COLLECTION-SET
    DltMessageCollectionSet                                                = 165,
    /// DLT-USER-NEEDS
    DltUserNeeds                                                           = 1911,
    /// DO-IP
    DoIp                                                                   = 2055,
    /// DO-IP-ACTIVATION-LINE-NEEDS
    DoIpActivationLineNeeds                                                = 2305,
    /// DO-IP-FUNCTIONAL-CLUSTER-DESIGN
    DoIpFunctionalClusterDesign                                            = 1961,
    /// DO-IP-GID-NEEDS
    DoIpGidNeeds                                                           = 559,
    /// DO-IP-GID-SYNCHRONIZATION-NEEDS
    DoIpGidSynchronizationNeeds                                            = 1587,
    /// DO-IP-INSTANTIATION
    DoIpInstantiation                                                      = 983,
    /// DO-IP-INTERFACE
    DoIpInterface                                                          = 548,
    /// DO-IP-LOGIC-ADDRESS
    DoIpLogicAddress                                                       = 2279,
    /// DO-IP-LOGIC-TARGET-ADDRESS-PROPS
    DoIpLogicTargetAddressProps                                            = 2469,
    /// DO-IP-LOGIC-TESTER-ADDRESS-PROPS
    DoIpLogicTesterAddressProps                                            = 1505,
    /// DO-IP-LOGICAL-ADDRESS
    DoIpLogicalAddress                                                     = 2145,
    /// DO-IP-NETWORK-CONFIGURATION-DESIGN
    DoIpNetworkConfigurationDesign                                         = 1935,
    /// DO-IP-POWER-MODE-STATUS-NEEDS
    DoIpPowerModeStatusNeeds                                               = 156,
    /// DO-IP-ROUTING-ACTIVATION
    DoIpRoutingActivation                                                  = 902,
    /// DO-IP-ROUTING-ACTIVATION-AUTHENTICATION-NEEDS
    DoIpRoutingActivationAuthenticationNeeds                               = 1394,
    /// DO-IP-ROUTING-ACTIVATION-CONFIRMATION-NEEDS
    DoIpRoutingActivationConfirmationNeeds                                 = 1427,
    /// DO-IP-SERVICE-NEEDS
    DoIpServiceNeeds                                                       = 2392,
    /// DO-IP-TP-CONFIG
    DoIpTpConfig                                                           = 1459,
    /// DO-NOT-INCLUDE
    DoNotInclude                                                           = 2833,
    /// DOCUMENT-ELEMENT-SCOPE
    DocumentElementScope                                                   = 2175,
    /// DOCUMENTATION
    Documentation                                                          = 2515,
    /// DOCUMENTATION-CONTEXT
    DocumentationContext                                                   = 1702,
    /// DOES-NOT-REPORT-EXECUTION-STATE
    DoesNotReportExecutionState                                            = 225,
    /// DOES-NOT-SUPPORT-BUFFER-LOCKING
    DoesNotSupportBufferLocking                                            = 1599,
    /// DOES-NOT-USE-LOGGING
    DoesNotUseLogging                                                      = 515,
    /// DOMAIN-PARTICIPANT-USER-DATA-QOS
    DomainParticipantUserDataQos                                           = 2487,
    /// DONT-INVALIDATE
    DontInvalidate                                                         = 1360,
    /// DROP
    Drop                                                                   = 1181,
    /// DROP-FRAME
    DropFrame                                                              = 484,
    /// DROP-UNTAGGED
    DropUntagged                                                           = 2395,
    /// DSA
    Dsa                                                                    = 962,
    /// DTC-STATUS-CHANGE-NOTIFICATION-NEEDS
    DtcStatusChangeNotificationNeeds                                       = 640,
    /// DYNAMIC
    Dynamic                                                                = 1704,
    /// DYNAMIC-PART-TRIGGER
    DynamicPartTrigger                                                     = 146,
    /// DZ
    Dz                                                                     = 376,
    /// E-2-E-PROFILE-COMPATIBILITY-PROPS
    E2EProfileCompatibilityProps                                           = 205,
    /// E-2-E-PROFILE-CONFIGURATION
    E2EProfileConfiguration                                                = 305,
    /// E-2-E-PROFILE-CONFIGURATION-SET
    E2EProfileConfigurationSet                                             = 1563,
    /// ECC
    Ecc                                                                    = 495,
    /// ECU
    Ecu                                                                    = 123,
    /// ECU-ABSTRACTION-SW-COMPONENT-TYPE
    EcuAbstractionSwComponentType                                          = 2934,
    /// ECU-INSTANCE
    EcuInstance                                                            = 2239,
    /// ECU-MANAGER
    EcuManager                                                             = 2557,
    /// ECU-MAPPING
    EcuMapping                                                             = 408,
    /// ECU-PARTITION
    EcuPartition                                                           = 2072,
    /// ECU-PARTITION-TO-CORE-MAPPING
    EcuPartitionToCoreMapping                                              = 2937,
    /// ECU-STATE-MGR-USER-NEEDS
    EcuStateMgrUserNeeds                                                   = 2225,
    /// ECU-TIMING
    EcuTiming                                                              = 150,
    /// ECUC-ABSTRACT-EXTERNAL-REFERENCE-DEF
    EcucAbstractExternalReferenceDef                                       = 2864,
    /// ECUC-ABSTRACT-INTERNAL-REFERENCE-DEF
    EcucAbstractInternalReferenceDef                                       = 1191,
    /// ECUC-ABSTRACT-REFERENCE-DEF
    EcucAbstractReferenceDef                                               = 485,
    /// ECUC-ABSTRACT-STRING-PARAM-DEF
    EcucAbstractStringParamDef                                             = 191,
    /// ECUC-ADD-INFO-PARAM-DEF
    EcucAddInfoParamDef                                                    = 2566,
    /// ECUC-BOOLEAN-PARAM-DEF
    EcucBooleanParamDef                                                    = 2477,
    /// ECUC-CHOICE-CONTAINER-DEF
    EcucChoiceContainerDef                                                 = 766,
    /// ECUC-CHOICE-REFERENCE-DEF
    EcucChoiceReferenceDef                                                 = 36,
    /// ECUC-COMMON-ATTRIBUTES
    EcucCommonAttributes                                                   = 2526,
    /// ECUC-CONTAINER-DEF
    EcucContainerDef                                                       = 1292,
    /// ECUC-CONTAINER-VALUE
    EcucContainerValue                                                     = 1610,
    /// ECUC-DEFINITION-COLLECTION
    EcucDefinitionCollection                                               = 142,
    /// ECUC-DEFINITION-ELEMENT
    EcucDefinitionElement                                                  = 2767,
    /// ECUC-DESTINATION-URI-DEF
    EcucDestinationUriDef                                                  = 2567,
    /// ECUC-DESTINATION-URI-DEF-SET
    EcucDestinationUriDefSet                                               = 1119,
    /// ECUC-ENUMERATION-LITERAL-DEF
    EcucEnumerationLiteralDef                                              = 2835,
    /// ECUC-ENUMERATION-PARAM-DEF
    EcucEnumerationParamDef                                                = 2814,
    /// ECUC-FLOAT-PARAM-DEF
    EcucFloatParamDef                                                      = 1713,
    /// ECUC-FOREIGN-REFERENCE-DEF
    EcucForeignReferenceDef                                                = 2182,
    /// ECUC-FUNCTION-NAME-DEF
    EcucFunctionNameDef                                                    = 229,
    /// ECUC-INSTANCE-REFERENCE-DEF
    EcucInstanceReferenceDef                                               = 2924,
    /// ECUC-INTEGER-PARAM-DEF
    EcucIntegerParamDef                                                    = 628,
    /// ECUC-LINKER-SYMBOL-DEF
    EcucLinkerSymbolDef                                                    = 2483,
    /// ECUC-MODULE-CONFIGURATION-VALUES
    EcucModuleConfigurationValues                                          = 1068,
    /// ECUC-MODULE-DEF
    EcucModuleDef                                                          = 2927,
    /// ECUC-MULTILINE-STRING-PARAM-DEF
    EcucMultilineStringParamDef                                            = 1212,
    /// ECUC-PARAM-CONF-CONTAINER-DEF
    EcucParamConfContainerDef                                              = 1572,
    /// ECUC-PARAMETER-DEF
    EcucParameterDef                                                       = 2410,
    /// ECUC-QUERY
    EcucQuery                                                              = 1579,
    /// ECUC-QUERY-EXPRESSION
    EcucQueryExpression                                                    = 1898,
    /// ECUC-REFERENCE-DEF
    EcucReferenceDef                                                       = 2518,
    /// ECUC-STRING-PARAM-DEF
    EcucStringParamDef                                                     = 1843,
    /// ECUC-SYMBOLIC-NAME-REFERENCE-DEF
    EcucSymbolicNameReferenceDef                                           = 2775,
    /// ECUC-URI-REFERENCE-DEF
    EcucUriReferenceDef                                                    = 2859,
    /// ECUC-VALIDATION-CONDITION
    EcucValidationCondition                                                = 2109,
    /// ECUC-VALUE-COLLECTION
    EcucValueCollection                                                    = 823,
    /// EDGE-NODE
    EdgeNode                                                               = 2743,
    /// EID-USE-API
    EidUseApi                                                              = 819,
    /// EID-USE-CONFIG-VALUE
    EidUseConfigValue                                                      = 263,
    /// EID-USE-MAC
    EidUseMac                                                              = 2777,
    /// EL
    El                                                                     = 945,
    /// EMISSION-RELATED-DTC
    EmissionRelatedDtc                                                     = 107,
    /// EN
    En                                                                     = 1580,
    /// ENABLE
    Enable                                                                 = 1254,
    /// ENABLED
    Enabled                                                                = 738,
    /// ENCRYPT-AND-SIGN
    EncryptAndSign                                                         = 2264,
    /// ENCRYPT-AND-SIGN-WITH-ORIGIN-AUTHENTICATION
    EncryptAndSignWithOriginAuthentication                                 = 2121,
    /// ENCRYPTION
    Encryption                                                             = 2549,
    /// END-2-END-EVENT-PROTECTION-PROPS
    End2EndEventProtectionProps                                            = 1338,
    /// END-2-END-METHOD-PROTECTION-PROPS
    End2EndMethodProtectionProps                                           = 1415,
    /// END-TO-END-PROTECTION
    EndToEndProtection                                                     = 2211,
    /// END-TO-END-PROTECTION-I-SIGNAL-I-PDU
    EndToEndProtectionISignalIPdu                                          = 147,
    /// END-TO-END-PROTECTION-SET
    EndToEndProtectionSet                                                  = 2010,
    /// END-TO-END-PROTECTION-VARIABLE-PROTOTYPE
    EndToEndProtectionVariablePrototype                                    = 1136,
    /// ENHANCED
    Enhanced                                                               = 2245,
    /// ENHANCED-TRAFFIC-SHAPER
    EnhancedTrafficShaper                                                  = 1083,
    /// ENUMERATION-MAPPING-TABLE
    EnumerationMappingTable                                                = 2056,
    /// EO
    Eo                                                                     = 965,
    /// EOC-EVENT-REF
    EocEventRef                                                            = 1613,
    /// EOC-EXECUTABLE-ENTITY-REF
    EocExecutableEntityRef                                                 = 1319,
    /// EOC-EXECUTABLE-ENTITY-REF-ABSTRACT
    EocExecutableEntityRefAbstract                                         = 448,
    /// EOC-EXECUTABLE-ENTITY-REF-GROUP
    EocExecutableEntityRefGroup                                            = 588,
    /// EPS
    Eps                                                                    = 2823,
    /// EQUAL
    Equal                                                                  = 2203,
    /// ERROR
    Error                                                                  = 698,
    /// ERROR-CORRECTION
    ErrorCorrection                                                        = 656,
    /// ERROR-DETECTION
    ErrorDetection                                                         = 1634,
    /// ERROR-TRACER
    ErrorTracer                                                            = 812,
    /// ERROR-TRACER-NEEDS
    ErrorTracerNeeds                                                       = 2828,
    /// ES
    Es                                                                     = 1893,
    /// ESP
    Esp                                                                    = 2436,
    /// ET
    Et                                                                     = 2732,
    /// ETH-IP-PROPS
    EthIpProps                                                             = 394,
    /// ETH-TCP-IP-ICMP-PROPS
    EthTcpIpIcmpProps                                                      = 1252,
    /// ETH-TCP-IP-PROPS
    EthTcpIpProps                                                          = 748,
    /// ETH-TP-CONFIG
    EthTpConfig                                                            = 2831,
    /// ETHERNET-CLUSTER
    EthernetCluster                                                        = 79,
    /// ETHERNET-COMMUNICATION-CONNECTOR
    EthernetCommunicationConnector                                         = 173,
    /// ETHERNET-COMMUNICATION-CONTROLLER
    EthernetCommunicationController                                        = 1699,
    /// ETHERNET-FRAME
    EthernetFrame                                                          = 2757,
    /// ETHERNET-FRAME-TRIGGERING
    EthernetFrameTriggering                                                = 2663,
    /// ETHERNET-MAC-RAW-DATA-STREAM-MAPPING
    EthernetMacRawDataStreamMapping                                        = 1758,
    /// ETHERNET-NETWORK-CONFIGURATION
    EthernetNetworkConfiguration                                           = 880,
    /// ETHERNET-PHYSICAL-CHANNEL
    EthernetPhysicalChannel                                                = 2478,
    /// ETHERNET-PRIORITY-REGENERATION
    EthernetPriorityRegeneration                                           = 1053,
    /// ETHERNET-RAW-DATA-STREAM-CLIENT-MAPPING
    EthernetRawDataStreamClientMapping                                     = 2049,
    /// ETHERNET-RAW-DATA-STREAM-GRANT
    EthernetRawDataStreamGrant                                             = 553,
    /// ETHERNET-RAW-DATA-STREAM-MAPPING
    EthernetRawDataStreamMapping                                           = 1167,
    /// ETHERNET-RAW-DATA-STREAM-SERVER-MAPPING
    EthernetRawDataStreamServerMapping                                     = 1110,
    /// ETHERNET-WAKEUP-SLEEP-ON-DATALINE-CONFIG
    EthernetWakeupSleepOnDatalineConfig                                    = 2555,
    /// ETHERNET-WAKEUP-SLEEP-ON-DATALINE-CONFIG-SET
    EthernetWakeupSleepOnDatalineConfigSet                                 = 176,
    /// ETP
    Etp                                                                    = 366,
    /// EU
    Eu                                                                     = 2102,
    /// EVALUATED-VARIANT-SET
    EvaluatedVariantSet                                                    = 2886,
    /// EVAP
    Evap                                                                   = 2827,
    /// EVAPPURGEFLOW
    Evappurgeflow                                                          = 1074,
    /// EVENT-ACCEPTANCE-DISABLED
    EventAcceptanceDisabled                                                = 2712,
    /// EVENT-ACCEPTANCE-ENABLED
    EventAcceptanceEnabled                                                 = 755,
    /// EVENT-COMBINATION-ON-RETRIEVAL
    EventCombinationOnRetrieval                                            = 892,
    /// EVENT-COMBINATION-ON-STORAGE
    EventCombinationOnStorage                                              = 1127,
    /// EVENT-HANDLER
    EventHandler                                                           = 1332,
    /// EVENT-MAPPING
    EventMapping                                                           = 2173,
    /// EVENT-STORAGE-DISABLED
    EventStorageDisabled                                                   = 568,
    /// EVENT-STORAGE-ENABLED
    EventStorageEnabled                                                    = 1419,
    /// EVENT-TRIGGERING-CONSTRAINT
    EventTriggeringConstraint                                              = 1280,
    /// EVENT-WINDOW-CURRENT-AND-FOLLOWING-CYCLE
    EventWindowCurrentAndFollowingCycle                                    = 1693,
    /// EVENT-WINDOW-CURRENT-CYCLE
    EventWindowCurrentCycle                                                = 309,
    /// EVENT-WINDOW-INFINITE
    EventWindowInfinite                                                    = 1717,
    /// EXACT-OR-ANY-MINOR-VERSION
    ExactOrAnyMinorVersion                                                 = 1468,
    /// EXAMPLE
    Example                                                                = 1429,
    /// EXCLUDE-FROM-FLASH
    ExcludeFromFlash                                                       = 1874,
    /// EXCLUSIVE
    Exclusive                                                              = 2680,
    /// EXCLUSIVE-AREA
    ExclusiveArea                                                          = 2275,
    /// EXCLUSIVE-AREA-NESTING-ORDER
    ExclusiveAreaNestingOrder                                              = 1499,
    /// EXECUTABLE
    Executable                                                             = 2569,
    /// EXECUTABLE-ENTITY
    ExecutableEntity                                                       = 163,
    /// EXECUTABLE-ENTITY-ACTIVATION-REASON
    ExecutableEntityActivationReason                                       = 2428,
    /// EXECUTABLE-GROUP
    ExecutableGroup                                                        = 723,
    /// EXECUTABLE-TIMING
    ExecutableTiming                                                       = 1317,
    /// EXECUTE
    Execute                                                                = 2420,
    /// EXECUTION-ORDER-CONSTRAINT
    ExecutionOrderConstraint                                               = 1620,
    /// EXECUTION-TIME
    ExecutionTime                                                          = 2212,
    /// EXECUTION-TIME-CONSTRAINT
    ExecutionTimeConstraint                                                = 99,
    /// EXERCISE
    Exercise                                                               = 860,
    /// EXPLICIT
    Explicit                                                               = 1382,
    /// EXPRESS
    Express                                                                = 1906,
    /// EXTEND
    Extend                                                                 = 692,
    /// EXTENDED
    Extended                                                               = 33,
    /// EXTERNAL-REPLACEMENT
    ExternalReplacement                                                    = 2816,
    /// EXTERNAL-TRIGGER-OCCURRED-EVENT
    ExternalTriggerOccurredEvent                                           = 294,
    /// EXTERNAL-TRIGGERING-POINT-IDENT
    ExternalTriggeringPointIdent                                           = 1092,
    /// FA
    Fa                                                                     = 2334,
    /// FAILURE-AND-SUCCESS
    FailureAndSuccess                                                      = 2039,
    /// FAILURE-ONLY
    FailureOnly                                                            = 1576,
    /// FALLBACK-TO-NON-TLS-CONNECTION
    FallbackToNonTlsConnection                                             = 418,
    /// FALSE
    False                                                                  = 763,
    /// FAST-FLASHING-MODE
    FastFlashingMode                                                       = 1925,
    /// FATAL
    Fatal                                                                  = 2925,
    /// FAULT
    Fault                                                                  = 1264,
    /// FDBAM
    Fdbam                                                                  = 482,
    /// FDBAMCMDT
    Fdbamcmdt                                                              = 2848,
    /// FDC-THRESHOLD
    FdcThreshold                                                           = 2919,
    /// FDCMDT
    Fdcmdt                                                                 = 1147,
    /// FI
    Fi                                                                     = 1470,
    /// FIBEX-ELEMENT
    FibexElement                                                           = 2042,
    /// FIELD
    Field                                                                  = 1777,
    /// FIELD-MAPPING
    FieldMapping                                                           = 2308,
    /// FILE
    File                                                                   = 2731,
    /// FILTERED
    Filtered                                                               = 798,
    /// FINISH
    Finish                                                                 = 2649,
    /// FIRE-AND-FORGET-MAPPING
    FireAndForgetMapping                                                   = 1786,
    /// FIRE-AND-FORGET-METHOD-MAPPING
    FireAndForgetMethodMapping                                             = 821,
    /// FIREWALL-RULE
    FirewallRule                                                           = 14,
    /// FIREWALL-STATE-SWITCH-INTERFACE
    FirewallStateSwitchInterface                                           = 2332,
    /// FIRST-CONTAINED-TRIGGER
    FirstContainedTrigger                                                  = 2435,
    /// FIRST-TO-SECOND
    FirstToSecond                                                          = 2363,
    /// FIT-TO-PAGE
    FitToPage                                                              = 2923,
    /// FIT-TO-TEXT
    FitToText                                                              = 2720,
    /// FIX-AXIS
    FixAxis                                                                = 2560,
    /// FIXED
    Fixed                                                                  = 637,
    /// FIXED-SIZE
    FixedSize                                                              = 1861,
    /// FIX_AXIS
    Fixaxis                                                                = 2174,
    /// FJ
    Fj                                                                     = 209,
    /// FLAT-INSTANCE-DESCRIPTOR
    FlatInstanceDescriptor                                                 = 3,
    /// FLAT-MAP
    FlatMap                                                                = 2504,
    /// FLEXRAY-AR-TP-CONFIG
    FlexrayArTpConfig                                                      = 272,
    /// FLEXRAY-AR-TP-NODE
    FlexrayArTpNode                                                        = 2315,
    /// FLEXRAY-CLUSTER
    FlexrayCluster                                                         = 360,
    /// FLEXRAY-COMMUNICATION-CONNECTOR
    FlexrayCommunicationConnector                                          = 1259,
    /// FLEXRAY-COMMUNICATION-CONTROLLER
    FlexrayCommunicationController                                         = 1009,
    /// FLEXRAY-FRAME
    FlexrayFrame                                                           = 2149,
    /// FLEXRAY-FRAME-TRIGGERING
    FlexrayFrameTriggering                                                 = 1980,
    /// FLEXRAY-NM-CLUSTER
    FlexrayNmCluster                                                       = 1454,
    /// FLEXRAY-NM-NODE
    FlexrayNmNode                                                          = 2798,
    /// FLEXRAY-PHYSICAL-CHANNEL
    FlexrayPhysicalChannel                                                 = 463,
    /// FLEXRAY-TP-CONFIG
    FlexrayTpConfig                                                        = 1930,
    /// FLEXRAY-TP-CONNECTION-CONTROL
    FlexrayTpConnectionControl                                             = 2634,
    /// FLEXRAY-TP-NODE
    FlexrayTpNode                                                          = 1816,
    /// FLEXRAY-TP-PDU-POOL
    FlexrayTpPduPool                                                       = 2131,
    /// FLOAT
    Float                                                                  = 1774,
    /// FLOAT-32
    Float32                                                                = 604,
    /// FLOAT-32-BIT
    Float32Bit                                                             = 1189,
    /// FLOAT-64
    Float64                                                                = 1249,
    /// FM-ATTRIBUTE-DEF
    FmAttributeDef                                                         = 31,
    /// FM-FEATURE
    FmFeature                                                              = 947,
    /// FM-FEATURE-MAP
    FmFeatureMap                                                           = 1757,
    /// FM-FEATURE-MAP-ASSERTION
    FmFeatureMapAssertion                                                  = 1575,
    /// FM-FEATURE-MAP-CONDITION
    FmFeatureMapCondition                                                  = 174,
    /// FM-FEATURE-MAP-ELEMENT
    FmFeatureMapElement                                                    = 957,
    /// FM-FEATURE-MODEL
    FmFeatureModel                                                         = 1097,
    /// FM-FEATURE-RELATION
    FmFeatureRelation                                                      = 2013,
    /// FM-FEATURE-RESTRICTION
    FmFeatureRestriction                                                   = 1592,
    /// FM-FEATURE-SELECTION
    FmFeatureSelection                                                     = 1093,
    /// FM-FEATURE-SELECTION-SET
    FmFeatureSelectionSet                                                  = 1800,
    /// FO
    Fo                                                                     = 168,
    /// FOR-ALL
    ForAll                                                                 = 1663,
    /// FORGET
    Forget                                                                 = 279,
    /// FORWARD-AS-IS
    ForwardAsIs                                                            = 48,
    /// FPP
    Fpp                                                                    = 2884,
    /// FR
    Fr                                                                     = 2393,
    /// FRAME
    Frame                                                                  = 2163,
    /// FRAME-ETHERNET-QUEUED-FOR-TRANSMISSION
    FrameEthernetQueuedForTransmission                                     = 2067,
    /// FRAME-ETHERNET-RECEIVED-BY-IF
    FrameEthernetReceivedByIf                                              = 2880,
    /// FRAME-ETHERNET-RECEIVED-ON-BUS
    FrameEthernetReceivedOnBus                                             = 1151,
    /// FRAME-ETHERNET-SENT-ON-BUS
    FrameEthernetSentOnBus                                                 = 1276,
    /// FRAME-PORT
    FramePort                                                              = 1369,
    /// FRAME-QUEUED-FOR-TRANSMISSION
    FrameQueuedForTransmission                                             = 2605,
    /// FRAME-RECEIVED-BY-IF
    FrameReceivedByIf                                                      = 2900,
    /// FRAME-TRANSMITTED-ON-BUS
    FrameTransmittedOnBus                                                  = 232,
    /// FRAME-TRIGGERING
    FrameTriggering                                                        = 44,
    /// FULL
    Full                                                                   = 2090,
    /// FULL-COM
    FullCom                                                                = 2825,
    /// FULL-DUPLEX-MODE
    FullDuplexMode                                                         = 1913,
    /// FUNCTION-GROUP-MODE-REQUEST-PHM-ACTION-ITEM
    FunctionGroupModeRequestPhmActionItem                                  = 1608,
    /// FUNCTION-GROUP-PORT-MAPPING
    FunctionGroupPortMapping                                               = 555,
    /// FUNCTION-GROUP-SET
    FunctionGroupSet                                                       = 2202,
    /// FUNCTION-GROUP-STATE-TO-NM-HANDLE
    FunctionGroupStateToNmHandle                                           = 151,
    /// FUNCTION-INHIBITION-AVAILABILITY-NEEDS
    FunctionInhibitionAvailabilityNeeds                                    = 1356,
    /// FUNCTION-INHIBITION-MANAGER
    FunctionInhibitionManager                                              = 2290,
    /// FUNCTION-INHIBITION-NEEDS
    FunctionInhibitionNeeds                                                = 720,
    /// FUNCTIONAL
    Functional                                                             = 639,
    /// FUNCTIONAL-ADDRESS
    FunctionalAddress                                                      = 1501,
    /// FUNCTIONAL-CAN-FD
    FunctionalCanFd                                                        = 680,
    /// FUNCTIONAL-CLUSTER-INTERACTS-WITH-DIAGNOSTIC-EVENT-MAPPING
    FunctionalClusterInteractsWithDiagnosticEventMapping                   = 270,
    /// FUNCTIONAL-CLUSTER-INTERACTS-WITH-FUNCTIONAL-CLUSTER-MAPPING
    FunctionalClusterInteractsWithFunctionalClusterMapping                 = 1098,
    /// FUNCTIONAL-CLUSTER-INTERACTS-WITH-PERSISTENCY-DEPLOYMENT-MAPPING
    FunctionalClusterInteractsWithPersistencyDeploymentMapping             = 1323,
    /// FUNCTIONAL-CLUSTER-TO-DLT-LOG-SINK-MAPPING
    FunctionalClusterToDltLogSinkMapping                                   = 759,
    /// FUNCTIONAL-CLUSTER-TO-SECURITY-EVENT-DEFINITION-MAPPING
    FunctionalClusterToSecurityEventDefinitionMapping                      = 2683,
    /// FURTHER-ACTION-BYTE-NEEDS
    FurtherActionByteNeeds                                                 = 204,
    /// FY
    Fy                                                                     = 2647,
    /// GA
    Ga                                                                     = 1686,
    /// GATEWAY
    Gateway                                                                = 624,
    /// GD
    Gd                                                                     = 2658,
    /// GENERAL-PARAMETER
    GeneralParameter                                                       = 2044,
    /// GENERAL-PURPOSE-CONNECTION
    GeneralPurposeConnection                                               = 691,
    /// GENERAL-PURPOSE-I-PDU
    GeneralPurposeIPdu                                                     = 2905,
    /// GENERAL-PURPOSE-PDU
    GeneralPurposePdu                                                      = 2236,
    /// GENERAL-PURPOSE-TIMER-SERVICE-NEEDS
    GeneralPurposeTimerServiceNeeds                                        = 963,
    /// GENERIC-DIAGNOSTIC-TRANSPORT-INSTANTIATION
    GenericDiagnosticTransportInstantiation                                = 2195,
    /// GENERIC-ETHERNET-FRAME
    GenericEthernetFrame                                                   = 1514,
    /// GENERIC-MODULE-INSTANTIATION
    GenericModuleInstantiation                                             = 1148,
    /// GENERIC-TP-CONNECTION
    GenericTpConnection                                                    = 500,
    /// GET
    Get                                                                    = 443,
    /// GETTER
    Getter                                                                 = 2774,
    /// GETTER-SETTER
    GetterSetter                                                           = 1668,
    /// GIF
    Gif                                                                    = 2512,
    /// GL
    Gl                                                                     = 1766,
    /// GLOBAL-SUPERVISION
    GlobalSupervision                                                      = 193,
    /// GLOBAL-SUPERVISION-ENTITY
    GlobalSupervisionEntity                                                = 786,
    /// GLOBAL-SUPERVISION-NEEDS
    GlobalSupervisionNeeds                                                 = 2773,
    /// GLOBAL-TIME-CAN-MASTER
    GlobalTimeCanMaster                                                    = 1684,
    /// GLOBAL-TIME-CAN-SLAVE
    GlobalTimeCanSlave                                                     = 2221,
    /// GLOBAL-TIME-DOMAIN
    GlobalTimeDomain                                                       = 2865,
    /// GLOBAL-TIME-ETH-MASTER
    GlobalTimeEthMaster                                                    = 1607,
    /// GLOBAL-TIME-ETH-SLAVE
    GlobalTimeEthSlave                                                     = 346,
    /// GLOBAL-TIME-FR-MASTER
    GlobalTimeFrMaster                                                     = 1443,
    /// GLOBAL-TIME-FR-SLAVE
    GlobalTimeFrSlave                                                      = 1196,
    /// GLOBAL-TIME-GATEWAY
    GlobalTimeGateway                                                      = 2666,
    /// GLOBAL-TIME-MASTER
    GlobalTimeMaster                                                       = 508,
    /// GLOBAL-TIME-SLAVE
    GlobalTimeSlave                                                        = 1260,
    /// GN
    Gn                                                                     = 2297,
    /// GRANT
    Grant                                                                  = 619,
    /// GRANT-DESIGN
    GrantDesign                                                            = 111,
    /// GRAYSCALE
    Grayscale                                                              = 1998,
    /// GROSS
    Gross                                                                  = 1710,
    /// GU
    Gu                                                                     = 1209,
    /// GZIP
    Gzip                                                                   = 2453,
    /// HA
    Ha                                                                     = 1882,
    /// HALF-DUPLEX-MODE
    HalfDuplexMode                                                         = 1460,
    /// HARDWARE-TEST-MANAGER
    HardwareTestManager                                                    = 1808,
    /// HARDWARE-TEST-NEEDS
    HardwareTestNeeds                                                      = 2716,
    /// HEAD
    Head                                                                   = 1891,
    /// HEALTH-CHANNEL
    HealthChannel                                                          = 2465,
    /// HEALTH-CHANNEL-EXTERNAL-MODE
    HealthChannelExternalMode                                              = 1900,
    /// HEALTH-CHANNEL-EXTERNAL-STATUS
    HealthChannelExternalStatus                                            = 2460,
    /// HEALTH-CHANNEL-SUPERVISION
    HealthChannelSupervision                                               = 2241,
    /// HEAP-USAGE
    HeapUsage                                                              = 2268,
    /// HI
    Hi                                                                     = 1721,
    /// HIERARCHICAL-EOC
    HierarchicalEoc                                                        = 1527,
    /// HIGH
    High                                                                   = 1071,
    /// HINT
    Hint                                                                   = 752,
    /// HOOK
    Hook                                                                   = 1126,
    /// HOST-PORT
    HostPort                                                               = 1035,
    /// HR
    Hr                                                                     = 1675,
    /// HU
    Hu                                                                     = 2826,
    /// HUB
    Hub                                                                    = 458,
    /// HW-ATTRIBUTE-DEF
    HwAttributeDef                                                         = 2066,
    /// HW-ATTRIBUTE-LITERAL-DEF
    HwAttributeLiteralDef                                                  = 2578,
    /// HW-CATEGORY
    HwCategory                                                             = 666,
    /// HW-DESCRIPTION-ENTITY
    HwDescriptionEntity                                                    = 136,
    /// HW-ELEMENT
    HwElement                                                              = 2164,
    /// HW-PIN
    HwPin                                                                  = 1236,
    /// HW-PIN-GROUP
    HwPinGroup                                                             = 2346,
    /// HW-TYPE
    HwType                                                                 = 1745,
    /// HY
    Hy                                                                     = 833,
    /// I-4-G
    I4G                                                                    = 894,
    /// I-PDU
    IPdu                                                                   = 1426,
    /// I-PDU-PORT
    IPduPort                                                               = 2292,
    /// I-PDU-RECEIVED-BY-COM
    IPduReceivedByCom                                                      = 1621,
    /// I-PDU-SENT-TO-IF
    IPduSentToIf                                                           = 227,
    /// I-PDU-TRIGGERING
    IPduTriggering                                                         = 1548,
    /// I-PV-6-EXT-HEADER-FILTER-LIST
    IPv6ExtHeaderFilterList                                                = 2312,
    /// I-PV-6-EXT-HEADER-FILTER-SET
    IPv6ExtHeaderFilterSet                                                 = 1709,
    /// I-SIGNAL
    ISignal                                                                = 2101,
    /// I-SIGNAL-AVAILABLE-FOR-RTE
    ISignalAvailableForRte                                                 = 1000,
    /// I-SIGNAL-GROUP
    ISignalGroup                                                           = 2491,
    /// I-SIGNAL-I-PDU
    ISignalIPdu                                                            = 2329,
    /// I-SIGNAL-I-PDU-GROUP
    ISignalIPduGroup                                                       = 1239,
    /// I-SIGNAL-PORT
    ISignalPort                                                            = 654,
    /// I-SIGNAL-PORT-TO-DIAGNOSTIC-EVENT-MAPPING
    ISignalPortToDiagnosticEventMapping                                    = 1974,
    /// I-SIGNAL-SENT-TO-COM
    ISignalSentToCom                                                       = 1156,
    /// I-SIGNAL-TO-I-PDU-MAPPING
    ISignalToIPduMapping                                                   = 2092,
    /// I-SIGNAL-TRIGGERING
    ISignalTriggering                                                      = 969,
    /// IA
    Ia                                                                     = 2285,
    /// IAM-MODULE-INSTANTIATION
    IamModuleInstantiation                                                 = 2394,
    /// ICMP
    Icmp                                                                   = 946,
    /// ICV-IGNORED
    IcvIgnored                                                             = 2506,
    /// ICV-NOT-SUPPORTED
    IcvNotSupported                                                        = 1616,
    /// ICV-NOT-VERIFIED
    IcvNotVerified                                                         = 2863,
    /// ICV-OPTIONAL
    IcvOptional                                                            = 681,
    /// ICV-SUPPORTED
    IcvSupported                                                           = 434,
    /// ICV-VERIFIED
    IcvVerified                                                            = 1515,
    /// IDENT-CAPTION
    IdentCaption                                                           = 1944,
    /// IDENTIFIABLE
    Identifiable                                                           = 2721,
    /// IDS-COMMON-ELEMENT
    IdsCommonElement                                                       = 980,
    /// IDS-DESIGN
    IdsDesign                                                              = 859,
    /// IDS-FUNCTIONAL-CLUSTER-DESIGN
    IdsFunctionalClusterDesign                                             = 2355,
    /// IDS-MAPPING
    IdsMapping                                                             = 2933,
    /// IDS-MGR-CUSTOM-TIMESTAMP-NEEDS
    IdsMgrCustomTimestampNeeds                                             = 2645,
    /// IDS-MGR-NEEDS
    IdsMgrNeeds                                                            = 1456,
    /// IDS-PLATFORM-INSTANTIATION
    IdsPlatformInstantiation                                               = 1341,
    /// IDSM-ABSTRACT-PORT-INTERFACE
    IdsmAbstractPortInterface                                              = 526,
    /// IDSM-CONTEXT-PROVIDER-INTERFACE
    IdsmContextProviderInterface                                           = 1524,
    /// IDSM-CONTEXT-PROVIDER-MAPPING
    IdsmContextProviderMapping                                             = 895,
    /// IDSM-INSTANCE
    IdsmInstance                                                           = 955,
    /// IDSM-MODULE-INSTANTIATION
    IdsmModuleInstantiation                                                = 2022,
    /// IDSM-MODULE-INSTANTIATION-TO-CRYPTO-KEY-SLOT-MAPPING
    IdsmModuleInstantiationToCryptoKeySlotMapping                          = 1186,
    /// IDSM-PROPERTIES
    IdsmProperties                                                         = 2785,
    /// IDSM-QUALIFIED-EVENT-RECEIVER-INTERFACE
    IdsmQualifiedEventReceiverInterface                                    = 89,
    /// IDSM-QUALIFIED-EVENT-RECEIVER-MAPPING
    IdsmQualifiedEventReceiverMapping                                      = 266,
    /// IDSM-RATE-LIMITATION
    IdsmRateLimitation                                                     = 875,
    /// IDSM-REPORTING-MODE-PROVIDER-INTERFACE
    IdsmReportingModeProviderInterface                                     = 2635,
    /// IDSM-REPORTING-MODE-PROVIDER-MAPPING
    IdsmReportingModeProviderMapping                                       = 1203,
    /// IDSM-TIMESTAMP-PROVIDER-INTERFACE
    IdsmTimestampProviderInterface                                         = 1480,
    /// IDSM-TIMESTAMP-PROVIDER-MAPPING
    IdsmTimestampProviderMapping                                           = 43,
    /// IDSM-TRAFFIC-LIMITATION
    IdsmTrafficLimitation                                                  = 2298,
    /// IE
    Ie                                                                     = 1251,
    /// IEC-61937
    Iec61937                                                               = 2291,
    /// IEEE-1722-ACF-BUS-PART-RAW-DATA-STREAM-CONSUMER-MAPPING
    Ieee1722AcfBusPartRawDataStreamConsumerMapping                         = 975,
    /// IEEE-1722-ACF-BUS-RAW-DATA-STREAM-CONSUMER-MAPPING
    Ieee1722AcfBusRawDataStreamConsumerMapping                             = 770,
    /// IEEE-1722-RAW-DATA-STREAM-CONSUMER-INTERFACE
    Ieee1722RawDataStreamConsumerInterface                                 = 244,
    /// IEEE-1722-RAW-DATA-STREAM-CONSUMER-MAPPING
    Ieee1722RawDataStreamConsumerMapping                                   = 2771,
    /// IEEE-1722-RAW-DATA-STREAM-MAPPING
    Ieee1722RawDataStreamMapping                                           = 2337,
    /// IEEE-1722-RAW-DATA-STREAM-PRODUCER-INTERFACE
    Ieee1722RawDataStreamProducerInterface                                 = 1921,
    /// IEEE-1722-RAW-DATA-STREAM-PRODUCER-MAPPING
    Ieee1722RawDataStreamProducerMapping                                   = 537,
    /// IEEE-1722-TP-AAF-CONNECTION
    Ieee1722TpAafConnection                                                = 2698,
    /// IEEE-1722-TP-ACF-BUS
    Ieee1722TpAcfBus                                                       = 483,
    /// IEEE-1722-TP-ACF-BUS-PART
    Ieee1722TpAcfBusPart                                                   = 758,
    /// IEEE-1722-TP-ACF-CAN
    Ieee1722TpAcfCan                                                       = 509,
    /// IEEE-1722-TP-ACF-CAN-PART
    Ieee1722TpAcfCanPart                                                   = 1237,
    /// IEEE-1722-TP-ACF-CONNECTION
    Ieee1722TpAcfConnection                                                = 2041,
    /// IEEE-1722-TP-ACF-LIN
    Ieee1722TpAcfLin                                                       = 2133,
    /// IEEE-1722-TP-ACF-LIN-PART
    Ieee1722TpAcfLinPart                                                   = 1392,
    /// IEEE-1722-TP-AV-CONNECTION
    Ieee1722TpAvConnection                                                 = 2086,
    /// IEEE-1722-TP-CONFIG
    Ieee1722TpConfig                                                       = 1366,
    /// IEEE-1722-TP-CONNECTION
    Ieee1722TpConnection                                                   = 2277,
    /// IEEE-1722-TP-CRF-CONNECTION
    Ieee1722TpCrfConnection                                                = 715,
    /// IEEE-1722-TP-ETHERNET-FRAME
    Ieee1722TpEthernetFrame                                                = 2185,
    /// IEEE-1722-TP-IIDC-CONNECTION
    Ieee1722TpIidcConnection                                               = 2159,
    /// IEEE-1722-TP-RVF-CONNECTION
    Ieee1722TpRvfConnection                                                = 800,
    /// IEEE802-11P
    Ieee802_11p                                                            = 267,
    /// IEEE802-1AS
    Ieee802_1as                                                            = 735,
    /// IEEE802-1AS-AUTOSAR
    Ieee802_1asAutosar                                                     = 1140,
    /// IGNITION
    Ignition                                                               = 336,
    /// IGNORE
    Ignore                                                                 = 1931,
    /// IK
    Ik                                                                     = 2480,
    /// IMMEDIATE
    Immediate                                                              = 1286,
    /// IMPLEMENTATION
    Implementation                                                         = 740,
    /// IMPLEMENTATION-DATA-TYPE
    ImplementationDataType                                                 = 2169,
    /// IMPLEMENTATION-DATA-TYPE-ELEMENT
    ImplementationDataTypeElement                                          = 936,
    /// IMPLEMENTATION-DATA-TYPE-ELEMENT-EXTENSION
    ImplementationDataTypeElementExtension                                 = 1784,
    /// IMPLEMENTATION-DATA-TYPE-EXTENSION
    ImplementationDataTypeExtension                                        = 2176,
    /// IMPLEMENTATION-PROPS
    ImplementationProps                                                    = 1211,
    /// IMPOSITION-TIME
    ImpositionTime                                                         = 2596,
    /// IMPOSITION-TIME-DEFINITION-GROUP
    ImpositionTimeDefinitionGroup                                          = 1529,
    /// IN
    In                                                                     = 493,
    /// INCLUDE-BUT-DO-NOT-START
    IncludeButDoNotStart                                                   = 728,
    /// INCREASING
    Increasing                                                             = 1871,
    /// INDEPENDENT-VLAN-LEARNING
    IndependentVlanLearning                                                = 1652,
    /// INDICATE
    Indicate                                                               = 489,
    /// INDICATOR-STATUS-NEEDS
    IndicatorStatusNeeds                                                   = 2954,
    /// INDIVIDUAL
    Individual                                                             = 141,
    /// INFINITE
    Infinite                                                               = 1847,
    /// INFINITE-TIME-TO-RESPONSE
    InfiniteTimeToResponse                                                 = 827,
    /// INFO
    Info                                                                   = 1959,
    /// INHERITED-FROM-ARRAY-ELEMENT-TYPE-SIZE
    InheritedFromArrayElementTypeSize                                      = 1983,
    /// INIT-EVENT
    InitEvent                                                              = 814,
    /// INLINE
    Inline                                                                 = 1120,
    /// INLINE-CONDITIONAL
    InlineConditional                                                      = 1220,
    /// INOUT
    Inout                                                                  = 1855,
    /// INSTALL
    Install                                                                = 2068,
    /// INSTANCE-ID
    InstanceId                                                             = 436,
    /// INSTRUCTION
    Instruction                                                            = 1976,
    /// INT-16-BIT
    Int16Bit                                                               = 1840,
    /// INT-24-BIT
    Int24Bit                                                               = 514,
    /// INT-32-BIT
    Int32Bit                                                               = 1497,
    /// INTEGER-32
    Integer32                                                              = 1754,
    /// INTEGER-64
    Integer64                                                              = 2199,
    /// INTER-LET-ONLY
    InterLetOnly                                                           = 2942,
    /// INTER-PARTITION-INTRA-ECU
    InterPartitionIntraEcu                                                 = 1457,
    /// INTERFACE-MAPPING
    InterfaceMapping                                                       = 2851,
    /// INTERFACE-MAPPING-SET
    InterfaceMappingSet                                                    = 140,
    /// INTERGRITY-AND-CONFIDENTIALITY
    IntergrityAndConfidentiality                                           = 595,
    /// INTERGRITY-WITHOUT-CONFIDENTIALITY
    IntergrityWithoutConfidentiality                                       = 2871,
    /// INTERNAL-BEHAVIOR
    InternalBehavior                                                       = 2894,
    /// INTERNAL-TRIGGER-OCCURRED-EVENT
    InternalTriggerOccurredEvent                                           = 1866,
    /// INTERNAL-TRIGGERING-POINT
    InternalTriggeringPoint                                                = 2791,
    /// INTERPOLATION-ROUTINE-MAPPING-SET
    InterpolationRoutineMappingSet                                         = 828,
    /// INTERRUPT
    Interrupt                                                              = 2660,
    /// INTERRUPT-CAT-1
    InterruptCat1                                                          = 632,
    /// INTERRUPT-CAT-2
    InterruptCat2                                                          = 1192,
    /// INTRA-LET-EOC
    IntraLetEoc                                                            = 1021,
    /// INTRUSION-DETECTION-SECURITY-MANAGEMENT
    IntrusionDetectionSecurityManagement                                   = 342,
    /// INVALID
    Invalid                                                                = 1218,
    /// IP-IAM-REMOTE-SUBJECT
    IpIamRemoteSubject                                                     = 2274,
    /// IP-SEC-CONFIG-PROPS
    IpSecConfigProps                                                       = 39,
    /// IP-SEC-IAM-REMOTE-SUBJECT
    IpSecIamRemoteSubject                                                  = 952,
    /// IP-SEC-RULE
    IpSecRule                                                              = 2235,
    /// IPSEC
    Ipsec                                                                  = 699,
    /// IS
    Is                                                                     = 206,
    /// IS-EQUAL
    IsEqual                                                                = 944,
    /// IS-EXPIRED
    IsExpired                                                              = 441,
    /// IS-FAILED
    IsFailed                                                               = 81,
    /// IS-GREATER-OR-EQUAL
    IsGreaterOrEqual                                                       = 1565,
    /// IS-GREATER-THAN
    IsGreaterThan                                                          = 1987,
    /// IS-GREATER-THAN-OR-EQUAL
    IsGreaterThanOrEqual                                                   = 455,
    /// IS-LESS-OR-EQUAL
    IsLessOrEqual                                                          = 2034,
    /// IS-LESS-THAN
    IsLessThan                                                             = 158,
    /// IS-LESS-THAN-OR-EQUAL
    IsLessThanOrEqual                                                      = 1294,
    /// IS-NOT-EQUAL
    IsNotEqual                                                             = 2593,
    /// IS-NOT-RELEVANT
    IsNotRelevant                                                          = 907,
    /// IS-OK
    IsOk                                                                   = 153,
    /// IS-RELEVANT
    IsRelevant                                                             = 580,
    /// IS-STOPPED
    IsStopped                                                              = 1102,
    /// ISO
    Iso                                                                    = 1238,
    /// ISO-11992--4
    Iso11992_4                                                             = 847,
    /// ISO-14229--1
    Iso14229_1                                                             = 818,
    /// ISO-15031--6
    Iso15031_6                                                             = 1779,
    /// ISO-6
    Iso6                                                                   = 2629,
    /// ISO-9141
    Iso9141                                                                = 97,
    /// IT
    It                                                                     = 1964,
    /// ITALIC
    Italic                                                                 = 864,
    /// ITU-BT-2020
    ItuBt2020                                                              = 2001,
    /// IW
    Iw                                                                     = 1390,
    /// J-1587
    J1587                                                                  = 914,
    /// J-1850
    J1850                                                                  = 324,
    /// J-1922
    J1922                                                                  = 2475,
    /// J-1939
    J1939                                                                  = 2379,
    /// J-1939-CLUSTER
    J1939Cluster                                                           = 2227,
    /// J-1939-CONTROLLER-APPLICATION
    J1939ControllerApplication                                             = 2375,
    /// J-1939-DCM
    J1939Dcm                                                               = 2697,
    /// J-1939-DCM-DM-19-SUPPORT
    J1939DcmDm19Support                                                    = 674,
    /// J-1939-DCM-I-PDU
    J1939DcmIPdu                                                           = 1801,
    /// J-1939-NM--AAC
    J1939NmAac                                                             = 1113,
    /// J-1939-NM--CCA
    J1939NmCca                                                             = 411,
    /// J-1939-NM--NCA
    J1939NmNca                                                             = 1387,
    /// J-1939-NM--SCA
    J1939NmSca                                                             = 2111,
    /// J-1939-NM--SVCA
    J1939NmSvca                                                            = 405,
    /// J-1939-NM-CLUSTER
    J1939NmCluster                                                         = 235,
    /// J-1939-NM-NODE
    J1939NmNode                                                            = 1560,
    /// J-1939-NODE
    J1939Node                                                              = 2307,
    /// J-1939-PROTECTED-I-PDU
    J1939ProtectedIPdu                                                     = 2783,
    /// J-1939-REQUEST-MANAGER
    J1939RequestManager                                                    = 603,
    /// J-1939-RM-INCOMING-REQUEST-SERVICE-NEEDS
    J1939RmIncomingRequestServiceNeeds                                     = 950,
    /// J-1939-RM-OUTGOING-REQUEST-SERVICE-NEEDS
    J1939RmOutgoingRequestServiceNeeds                                     = 377,
    /// J-1939-SHARED-ADDRESS-CLUSTER
    J1939SharedAddressCluster                                              = 1945,
    /// J-1939-TP-CONFIG
    J1939TpConfig                                                          = 269,
    /// J-1939-TP-NODE
    J1939TpNode                                                            = 1662,
    /// J-19391
    J19391                                                                 = 114,
    /// J-193910
    J193910                                                                = 1358,
    /// J-193911
    J193911                                                                = 1011,
    /// J-19392
    J19392                                                                 = 1813,
    /// J-19393
    J19393                                                                 = 1182,
    /// J-19394
    J19394                                                                 = 2876,
    /// J-19395
    J19395                                                                 = 868,
    /// J-19396
    J19396                                                                 = 1265,
    /// J-19397
    J19397                                                                 = 1933,
    /// J-19398
    J19398                                                                 = 620,
    /// J-19399
    J19399                                                                 = 1567,
    /// JA
    Ja                                                                     = 1558,
    /// JAVA
    Java                                                                   = 1525,
    /// JI
    Ji                                                                     = 839,
    /// JPG
    Jpg                                                                    = 2877,
    /// JUSTIFY
    Justify                                                                = 1464,
    /// JW
    Jw                                                                     = 88,
    /// KA
    Ka                                                                     = 1245,
    /// KEEP
    Keep                                                                   = 2610,
    /// KEEP-ALL
    KeepAll                                                                = 2348,
    /// KEEP-AND-FAIL
    KeepAndFail                                                            = 2150,
    /// KEEP-EXISTING
    KeepExisting                                                           = 1452,
    /// KEEP-LAST
    KeepLast                                                               = 733,
    /// KEY-DERIVATION
    KeyDerivation                                                          = 1700,
    /// KEY-SERVER
    KeyServer                                                              = 811,
    /// KEY-STORAGE
    KeyStorage                                                             = 920,
    /// KEYWORD
    Keyword                                                                = 524,
    /// KEYWORD-SET
    KeywordSet                                                             = 2134,
    /// KK
    Kk                                                                     = 904,
    /// KL
    Kl                                                                     = 1178,
    /// KM
    Km                                                                     = 2755,
    /// KN
    Kn                                                                     = 1683,
    /// KO
    Ko                                                                     = 475,
    /// KS
    Ks                                                                     = 697,
    /// KU
    Ku                                                                     = 570,
    /// KY
    Ky                                                                     = 1484,
    /// LA
    La                                                                     = 1603,
    /// LAND
    Land                                                                   = 1860,
    /// LAST-FAILED
    LastFailed                                                             = 1070,
    /// LAST-IS-BEST
    LastIsBest                                                             = 1404,
    /// LAST-MODE
    LastMode                                                               = 1642,
    /// LATENCY-TIMING-CONSTRAINT
    LatencyTimingConstraint                                                = 1130,
    /// LEAF-OF-TARGET-CONTAINER
    LeafOfTargetContainer                                                  = 1346,
    /// LEFT
    Left                                                                   = 1298,
    /// LEGACY
    Legacy                                                                 = 1485,
    /// LIFE-CYCLE-INFO-SET
    LifeCycleInfoSet                                                       = 312,
    /// LIFE-CYCLE-STATE
    LifeCycleState                                                         = 1889,
    /// LIFE-CYCLE-STATE-DEFINITION-GROUP
    LifeCycleStateDefinitionGroup                                          = 2887,
    /// LIGHT
    Light                                                                  = 16,
    /// LIMIT
    Limit                                                                  = 2471,
    /// LIMIT-TO-PAGE
    LimitToPage                                                            = 1152,
    /// LIMIT-TO-TEXT
    LimitToText                                                            = 1946,
    /// LIN-CLUSTER
    LinCluster                                                             = 1670,
    /// LIN-COMMUNICATION-CONNECTOR
    LinCommunicationConnector                                              = 1488,
    /// LIN-COMMUNICATION-CONTROLLER
    LinCommunicationController                                             = 1673,
    /// LIN-EVENT-TRIGGERED-FRAME
    LinEventTriggeredFrame                                                 = 2807,
    /// LIN-FRAME
    LinFrame                                                               = 528,
    /// LIN-FRAME-TRIGGERING
    LinFrameTriggering                                                     = 1489,
    /// LIN-MASTER
    LinMaster                                                              = 2054,
    /// LIN-NM-CLUSTER
    LinNmCluster                                                           = 2070,
    /// LIN-PHYSICAL-CHANNEL
    LinPhysicalChannel                                                     = 256,
    /// LIN-SCHEDULE-TABLE
    LinScheduleTable                                                       = 2053,
    /// LIN-SLAVE
    LinSlave                                                               = 2921,
    /// LIN-SLAVE-CONFIG-IDENT
    LinSlaveConfigIdent                                                    = 1573,
    /// LIN-SPORADIC-FRAME
    LinSporadicFrame                                                       = 1442,
    /// LIN-TP-CONFIG
    LinTpConfig                                                            = 1794,
    /// LIN-TP-NODE
    LinTpNode                                                              = 737,
    /// LIN-UNCONDITIONAL-FRAME
    LinUnconditionalFrame                                                  = 1059,
    /// LINK
    Link                                                                   = 2860,
    /// LINK-LOCAL
    LinkLocal                                                              = 1322,
    /// LINK-LOCAL--DOIP
    LinkLocalDoip                                                          = 2263,
    /// LINK-TIME
    LinkTime                                                               = 832,
    /// LINKER
    Linker                                                                 = 593,
    /// LISTEN
    Listen                                                                 = 1466,
    /// LN
    Ln                                                                     = 1763,
    /// LO
    Lo                                                                     = 546,
    /// LOCAL
    Local                                                                  = 2413,
    /// LOCAL-SUPERVISION
    LocalSupervision                                                       = 1283,
    /// LOG-AND-TRACE-INSTANTIATION
    LogAndTraceInstantiation                                               = 1166,
    /// LOG-AND-TRACE-INTERFACE
    LogAndTraceInterface                                                   = 1851,
    /// LOG-AND-TRACE-MESSAGE-COLLECTION-SET
    LogAndTraceMessageCollectionSet                                        = 2490,
    /// LOGIC-ADDRESS
    LogicAddress                                                           = 583,
    /// LOGICAL-AND
    LogicalAnd                                                             = 2321,
    /// LOGICAL-EXPRESSION
    LogicalExpression                                                      = 78,
    /// LOGICAL-OR
    LogicalOr                                                              = 2728,
    /// LOGICAL-SUPERVISION
    LogicalSupervision                                                     = 278,
    /// LONG-HEADER
    LongHeader                                                             = 2571,
    /// LOW
    Low                                                                    = 602,
    /// LOWER-12-BIT
    Lower12Bit                                                             = 1650,
    /// LOWER-8-BIT
    Lower8Bit                                                              = 248,
    /// LT
    Lt                                                                     = 264,
    /// LT-AFFECTS-PB
    LtAffectsPb                                                            = 561,
    /// LT-MESSAGE-COLLECTION-TO-PORT-PROTOTYPE-MAPPING
    LtMessageCollectionToPortPrototypeMapping                              = 2008,
    /// LTS-13
    Lts13                                                                  = 1624,
    /// LV
    Lv                                                                     = 1099,
    /// MAC-ADDRESS-VLAN-MEMBERSHIP
    MacAddressVlanMembership                                               = 242,
    /// MAC-LAYER-RAW-DATA-STREAM-INTERFACE
    MacLayerRawDataStreamInterface                                         = 2844,
    /// MAC-MULTICAST-GROUP
    MacMulticastGroup                                                      = 2898,
    /// MAC-SEC-BYPASSED-COMMUNICATION
    MacSecBypassedCommunication                                            = 295,
    /// MAC-SEC-CONNECTIVITY-ASSOCIATION
    MacSecConnectivityAssociation                                          = 1121,
    /// MAC-SEC-GLOBAL-KAY-PROPS
    MacSecGlobalKayProps                                                   = 2643,
    /// MAC-SEC-KAY-PARTICIPANT
    MacSecKayParticipant                                                   = 1004,
    /// MAC-SEC-PARTICIPANT-SET
    MacSecParticipantSet                                                   = 649,
    /// MACHINE
    Machine                                                                = 260,
    /// MACHINE-CYCLE
    MachineCycle                                                           = 2198,
    /// MACHINE-DESIGN
    MachineDesign                                                          = 1184,
    /// MACHINE-MODE-REQUEST-PHM-ACTION-ITEM
    MachineModeRequestPhmActionItem                                        = 938,
    /// MACHINE-TIMING
    MachineTiming                                                          = 170,
    /// MACRO
    Macro                                                                  = 732,
    /// MALFUNCTION
    Malfunction                                                            = 929,
    /// MANUAL-BY-PARTICIPANT
    ManualByParticipant                                                    = 2568,
    /// MANUAL-BY-TOPIC
    ManualByTopic                                                          = 1988,
    /// MANUFACTURING
    Manufacturing                                                          = 461,
    /// MAPPING-SCOPE-CORE
    MappingScopeCore                                                       = 298,
    /// MAPPING-SCOPE-ECU
    MappingScopeEcu                                                        = 2501,
    /// MAPPING-SCOPE-PARTITION
    MappingScopePartition                                                  = 1999,
    /// MASEKD-NEW-EQUALS-MASKED-OLD
    MasekdNewEqualsMaskedOld                                               = 1314,
    /// MASEKD-NEW-EQUALS-X
    MasekdNewEqualsX                                                       = 1215,
    /// MASKED-NEW-DIFFERS-MASKED-OLD
    MaskedNewDiffersMaskedOld                                              = 2472,
    /// MASKED-NEW-DIFFERS-X
    MaskedNewDiffersX                                                      = 237,
    /// MASKED-NEW-EQUALS-MASKED-OLD
    MaskedNewEqualsMaskedOld                                               = 1393,
    /// MASKED-NEW-EQUALS-X
    MaskedNewEqualsX                                                       = 1550,
    /// MASTER
    Master                                                                 = 2914,
    /// MASTER-ECU
    MasterEcu                                                              = 626,
    /// MAX
    Max                                                                    = 143,
    /// MC-DATA-INSTANCE
    McDataInstance                                                         = 2806,
    /// MC-FUNCTION
    McFunction                                                             = 253,
    /// MC-GROUP
    McGroup                                                                = 1026,
    /// MEASURED-EXECUTION-TIME
    MeasuredExecutionTime                                                  = 1230,
    /// MEASURED-HEAP-USAGE
    MeasuredHeapUsage                                                      = 2278,
    /// MEASURED-STACK-USAGE
    MeasuredStackUsage                                                     = 1658,
    /// MEASUREMENT-POINT
    MeasurementPoint                                                       = 1880,
    /// MEDIUM
    Medium                                                                 = 2269,
    /// MEMORY-SECTION
    MemorySection                                                          = 730,
    /// MEMORY-USAGE
    MemoryUsage                                                            = 581,
    /// MESSAGE-TO-BYPASS-CAN-SEC-COMMUNICATION-MAPPING
    MessageToBypassCanSecCommunicationMapping                              = 57,
    /// MESSAGE-TO-CAN-SEC-SECURE-CHANNEL-MAPPING
    MessageToCanSecSecureChannelMapping                                    = 481,
    /// METHOD-MAPPING
    MethodMapping                                                          = 1289,
    /// MG
    Mg                                                                     = 2584,
    /// MI
    Mi                                                                     = 1159,
    /// MIDDLE
    Middle                                                                 = 2276,
    /// MIN
    Min                                                                    = 659,
    /// MINIMUM-MINOR-VERSION
    MinimumMinorVersion                                                    = 154,
    /// MIXED
    Mixed                                                                  = 2209,
    /// MIXED-29-BIT
    Mixed29Bit                                                             = 883,
    /// MK
    Mk                                                                     = 1968,
    /// ML
    Ml                                                                     = 423,
    /// MN
    Mn                                                                     = 2366,
    /// MO
    Mo                                                                     = 1637,
    /// MODE-ACCESS-POINT-IDENT
    ModeAccessPointIdent                                                   = 1858,
    /// MODE-DECLARATION
    ModeDeclaration                                                        = 1217,
    /// MODE-DECLARATION-GROUP
    ModeDeclarationGroup                                                   = 653,
    /// MODE-DECLARATION-GROUP-PROTOTYPE
    ModeDeclarationGroupPrototype                                          = 807,
    /// MODE-DECLARATION-MAPPING
    ModeDeclarationMapping                                                 = 2349,
    /// MODE-DECLARATION-MAPPING-SET
    ModeDeclarationMappingSet                                              = 987,
    /// MODE-DECLARATION-REQUESTED
    ModeDeclarationRequested                                               = 1157,
    /// MODE-DECLARATION-SWITCH-COMPLETED
    ModeDeclarationSwitchCompleted                                         = 1596,
    /// MODE-DECLARATION-SWITCH-INITIATED
    ModeDeclarationSwitchInitiated                                         = 1491,
    /// MODE-INTERFACE-MAPPING
    ModeInterfaceMapping                                                   = 429,
    /// MODE-SWITCH-INTERFACE
    ModeSwitchInterface                                                    = 2021,
    /// MODE-SWITCH-POINT
    ModeSwitchPoint                                                        = 1141,
    /// MODE-SWITCH-SENDER-COM-SPEC-PROPS
    ModeSwitchSenderComSpecProps                                           = 2809,
    /// MODE-SWITCHED-ACK-EVENT
    ModeSwitchedAckEvent                                                   = 1738,
    /// MODE-TRANSITION
    ModeTransition                                                         = 2834,
    /// MODELED
    Modeled                                                                = 1361,
    /// MONITOR-MODE
    MonitorMode                                                            = 725,
    /// MONO
    Mono                                                                   = 1072,
    /// MONOCHROME
    Monochrome                                                             = 1448,
    /// MONOTONOUS
    Monotonous                                                             = 836,
    /// MOST-SIGNIFICANT-BYTE-FIRST
    MostSignificantByteFirst                                               = 1306,
    /// MOST-SIGNIFICANT-BYTE-LAST
    MostSignificantByteLast                                                = 1057,
    /// MR
    Mr                                                                     = 764,
    /// MS
    Ms                                                                     = 2552,
    /// MT
    Mt                                                                     = 2576,
    /// MULTICORE-REENTRANT
    MulticoreReentrant                                                     = 792,
    /// MULTILANGUAGE-REFERRABLE
    MultilanguageReferrable                                                = 782,
    /// MULTIPLE
    Multiple                                                               = 1530,
    /// MULTIPLE-OCCURRENCES
    MultipleOccurrences                                                    = 1552,
    /// MULTIPLEXED-I-PDU
    MultiplexedIPdu                                                        = 374,
    /// MY
    My                                                                     = 949,
    /// N-PDU
    NPdu                                                                   = 775,
    /// NA
    Na                                                                     = 1085,
    /// NAND
    Nand                                                                   = 1939,
    /// NE
    Ne                                                                     = 1956,
    /// NET
    Net                                                                    = 30,
    /// NETWORK
    Network                                                                = 1680,
    /// NETWORK-CONFIGURATION
    NetworkConfiguration                                                   = 2794,
    /// NETWORK-ENDPOINT
    NetworkEndpoint                                                        = 1002,
    /// NETWORK-HANDLE-PORT-MAPPING
    NetworkHandlePortMapping                                               = 2250,
    /// NETWORK-MANAGEMENT-PORT-INTERFACE
    NetworkManagementPortInterface                                         = 2770,
    /// NETWORK-REPRESENTATION-FROM-COM-SPEC
    NetworkRepresentationFromComSpec                                       = 1232,
    /// NEVER
    Never                                                                  = 404,
    /// NEW-IS-DIFFERENT
    NewIsDifferent                                                         = 1482,
    /// NEW-IS-EQUAL
    NewIsEqual                                                             = 1726,
    /// NEW-IS-GREATER
    NewIsGreater                                                           = 451,
    /// NEW-IS-GREATER-OR-EQUAL
    NewIsGreaterOrEqual                                                    = 542,
    /// NEW-IS-LESS
    NewIsLess                                                              = 2411,
    /// NEW-IS-LESS-OR-EQUAL
    NewIsLessOrEqual                                                       = 1490,
    /// NEW-IS-OUTSIDE
    NewIsOutside                                                           = 1711,
    /// NEW-IS-WITHIN
    NewIsWithin                                                            = 126,
    /// NEWLINE
    Newline                                                                = 1943,
    /// NEWLINE-IF-NECESSARY
    NewlineIfNecessary                                                     = 2838,
    /// NFOLD
    Nfold                                                                  = 507,
    /// NL
    Nl                                                                     = 2248,
    /// NM-CLUSTER
    NmCluster                                                              = 1422,
    /// NM-CONFIG
    NmConfig                                                               = 2857,
    /// NM-ECU
    NmEcu                                                                  = 2638,
    /// NM-HANDLE-ACTIVE-TO-FUNCTION-GROUP-STATE
    NmHandleActiveToFunctionGroupState                                     = 1229,
    /// NM-HANDLE-INACTIVE-TO-FUNCTION-GROUP-STATE
    NmHandleInactiveToFunctionGroupState                                   = 101,
    /// NM-HANDLE-TO-FUNCTION-GROUP-STATE-MAPPING
    NmHandleToFunctionGroupStateMapping                                    = 558,
    /// NM-INSTANTIATION
    NmInstantiation                                                        = 339,
    /// NM-INTERACTS-WITH-SM-MAPPING
    NmInteractsWithSmMapping                                               = 1146,
    /// NM-NETWORK-HANDLE
    NmNetworkHandle                                                        = 627,
    /// NM-NODE
    NmNode                                                                 = 1158,
    /// NM-PDU
    NmPdu                                                                  = 1728,
    /// NO
    No                                                                     = 982,
    /// NO-ACK
    NoAck                                                                  = 2752,
    /// NO-AFFECT
    NoAffect                                                               = 1471,
    /// NO-BOOT
    NoBoot                                                                 = 2306,
    /// NO-BREAK
    NoBreak                                                                = 92,
    /// NO-CHECKPOINT-SUPERVISION
    NoCheckpointSupervision                                                = 1812,
    /// NO-COM
    NoCom                                                                  = 1200,
    /// NO-CONSISTENCY-MECHANISM
    NoConsistencyMechanism                                                 = 612,
    /// NO-DEFAULT
    NoDefault                                                              = 2931,
    /// NO-FLOAT
    NoFloat                                                                = 2810,
    /// NO-HEADER
    NoHeader                                                               = 479,
    /// NO-KEEP
    NoKeep                                                                 = 301,
    /// NO-MONOTONY
    NoMonotony                                                             = 2344,
    /// NO-NEWLINE
    NoNewline                                                              = 217,
    /// NO-OBD-SUPPORT
    NoObdSupport                                                           = 80,
    /// NO-PGWIDE
    NoPgwide                                                               = 1311,
    /// NO-PROTECTION
    NoProtection                                                           = 529,
    /// NO-RETURN-VALUE-PROVIDED
    NoReturnValueProvided                                                  = 838,
    /// NO-SHOW-ALIAS-NAME
    NoShowAliasName                                                        = 2380,
    /// NO-SHOW-CATEGORY
    NoShowCategory                                                         = 1752,
    /// NO-SHOW-CONTENT
    NoShowContent                                                          = 795,
    /// NO-SHOW-LONG-NAME
    NoShowLongName                                                         = 2537,
    /// NO-SHOW-NUMBER
    NoShowNumber                                                           = 2404,
    /// NO-SHOW-PAGE
    NoShowPage                                                             = 622,
    /// NO-SHOW-SEE
    NoShowSee                                                              = 2651,
    /// NO-SHOW-SHORT-NAME
    NoShowShortName                                                        = 2,
    /// NO-SHOW-TYPE
    NoShowType                                                             = 579,
    /// NO-SLOPPY
    NoSloppy                                                               = 670,
    /// NO-STATUS-BYTE-CHANGE
    NoStatusByteChange                                                     = 2575,
    /// NO-STORE-EVENT
    NoStoreEvent                                                           = 1169,
    /// NO-SUPERVISION
    NoSupervision                                                          = 1744,
    /// NO-SUPPORT
    NoSupport                                                              = 2621,
    /// NO-TRANSFORMER-ERROR-HANDLING
    NoTransformerErrorHandling                                             = 2412,
    /// NO-TRANSFORMER-STATUS-FORWARDING
    NoTransformerStatusForwarding                                          = 2802,
    /// NO-TRUSTED-PLATFORM-SUPPORT
    NoTrustedPlatformSupport                                               = 447,
    /// NODE
    Node                                                                   = 2620,
    /// NOHREF
    Nohref                                                                 = 1372,
    /// NON-EMMISSION-RELATED-DTC
    NonEmmissionRelatedDtc                                                 = 1115,
    /// NON-OS-MODULE-INSTANTIATION
    NonOsModuleInstantiation                                               = 2861,
    /// NON-REENTRANT
    NonReentrant                                                           = 1690,
    /// NON-VOLATILE
    NonVolatile                                                            = 2006,
    /// NON-VOLATILE-RAM-MANAGER
    NonVolatileRamManager                                                  = 1029,
    /// NONE
    None                                                                   = 2017,
    /// NORMALFIXED
    Normalfixed                                                            = 1769,
    /// NOT
    Not                                                                    = 2080,
    /// NOT-ACCESSIBLE
    NotAccessible                                                          = 132,
    /// NOT-AVAILABLE
    NotAvailable                                                           = 1469,
    /// NOT-DEFINED
    NotDefined                                                             = 551,
    /// NOT-EQUAL
    NotEqual                                                               = 24,
    /// NOT-SENT
    NotSent                                                                = 577,
    /// NOT-TESTED
    NotTested                                                              = 1793,
    /// NOT-VALID
    NotValid                                                               = 1295,
    /// NOTHING
    Nothing                                                                = 1666,
    /// NOTIFICATION
    Notification                                                           = 967,
    /// NTP--RFC-958
    NtpRfc958                                                              = 910,
    /// NUMBER
    Number                                                                 = 2387,
    /// NV-BLOCK-DESCRIPTOR
    NvBlockDescriptor                                                      = 1226,
    /// NV-BLOCK-NEEDS
    NvBlockNeeds                                                           = 2722,
    /// NV-BLOCK-SW-COMPONENT-TYPE
    NvBlockSwComponentType                                                 = 347,
    /// NV-DATA-INTERFACE
    NvDataInterface                                                        = 1406,
    /// NV-RAM-MANAGER
    NvRamManager                                                           = 981,
    /// OBD
    Obd                                                                    = 679,
    /// OBD-CONTROL-SERVICE-NEEDS
    ObdControlServiceNeeds                                                 = 1664,
    /// OBD-DCY
    ObdDcy                                                                 = 1903,
    /// OBD-DRIVING-CYCLE
    ObdDrivingCycle                                                        = 303,
    /// OBD-INFO-SERVICE-NEEDS
    ObdInfoServiceNeeds                                                    = 569,
    /// OBD-MONITOR-SERVICE-NEEDS
    ObdMonitorServiceNeeds                                                 = 2397,
    /// OBD-PID-SERVICE-NEEDS
    ObdPidServiceNeeds                                                     = 1453,
    /// OBD-RATIO-DENOMINATOR-NEEDS
    ObdRatioDenominatorNeeds                                               = 1261,
    /// OBD-RATIO-SERVICE-NEEDS
    ObdRatioServiceNeeds                                                   = 1247,
    /// OBJECT
    Object                                                                 = 1730,
    /// OBSERVER
    Observer                                                               = 2094,
    /// OBSERVER-BASED
    ObserverBased                                                          = 2372,
    /// OC
    Oc                                                                     = 2319,
    /// OCCURENCE
    Occurence                                                              = 887,
    /// OEM-BOOT
    OemBoot                                                                = 2377,
    /// OEM-BOOT-RESP-APP
    OemBootRespApp                                                         = 1233,
    /// OFF
    Off                                                                    = 2912,
    /// OFFSET
    Offset                                                                 = 2624,
    /// OFFSET-TIMING-CONSTRAINT
    OffsetTimingConstraint                                                 = 1910,
    /// OM
    Om                                                                     = 1985,
    /// ON-CHANGE
    OnChange                                                               = 9,
    /// ON-CHANGE-OF-DATA-IDENTIFIER
    OnChangeOfDataIdentifier                                               = 2123,
    /// ON-COMPARISON-OF-VALUES
    OnComparisonOfValues                                                   = 605,
    /// ON-DTC-STATUS-CHANGE
    OnDtcStatusChange                                                      = 985,
    /// ON-ENTRY
    OnEntry                                                                = 428,
    /// ON-EXIT
    OnExit                                                                 = 2525,
    /// ON-TRANSITION
    OnTransition                                                           = 504,
    /// ONE-EVERY-N
    OneEveryN                                                              = 2772,
    /// ONLY-THIS-CYCLE-AND-READINESS
    OnlyThisCycleAndReadiness                                              = 2639,
    /// OPAQUE
    Opaque                                                                 = 2382,
    /// OPEN
    Open                                                                   = 1803,
    /// OPERATING-SYSTEM
    OperatingSystem                                                        = 2682,
    /// OPERATION-CALL-RECEIVED
    OperationCallReceived                                                  = 2930,
    /// OPERATION-CALL-RESPONSE-RECEIVED
    OperationCallResponseReceived                                          = 1677,
    /// OPERATION-CALL-RESPONSE-SENT
    OperationCallResponseSent                                              = 606,
    /// OPERATION-CALLED
    OperationCalled                                                        = 398,
    /// OPERATION-INVOKED-EVENT
    OperationInvokedEvent                                                  = 1365,
    /// OPTIONS
    Options                                                                = 830,
    /// OR
    Or                                                                     = 1742,
    /// ORDINARY-EOC
    OrdinaryEoc                                                            = 112,
    /// OS-MODULE-INSTANTIATION
    OsModuleInstantiation                                                  = 2497,
    /// OS-TASK-EXECUTION-EVENT
    OsTaskExecutionEvent                                                   = 2172,
    /// OS-TASK-PROXY
    OsTaskProxy                                                            = 1549,
    /// OTHER
    Other                                                                  = 2918,
    /// OUT
    Out                                                                    = 2267,
    /// OVERRIDE
    Override                                                               = 350,
    /// OVERWRITE
    Overwrite                                                              = 1932,
    /// P-PORT-PROTOTYPE
    PPortPrototype                                                         = 317,
    /// PA
    Pa                                                                     = 383,
    /// PACKAGEABLE-ELEMENT
    PackageableElement                                                     = 1512,
    /// PARAMETER-ACCESS
    ParameterAccess                                                        = 1073,
    /// PARAMETER-DATA-PROTOTYPE
    ParameterDataPrototype                                                 = 20,
    /// PARAMETER-INTERFACE
    ParameterInterface                                                     = 2215,
    /// PARAMETER-SW-COMPONENT-TYPE
    ParameterSwComponentType                                               = 1798,
    /// PARTIAL-NETWORK
    PartialNetwork                                                         = 2561,
    /// PARTITION
    Partition                                                              = 621,
    /// PASS-THROUGH-SW-CONNECTOR
    PassThroughSwConnector                                                 = 1854,
    /// PASSIVE
    Passive                                                                = 66,
    /// PASSTHROUGH
    Passthrough                                                            = 1984,
    /// PAYLOAD-AS-ARRAY
    PayloadAsArray                                                         = 717,
    /// PAYLOAD-AS-POINTER-TO-ARRAY
    PayloadAsPointerToArray                                                = 2708,
    /// PC-AFFECTS-LT
    PcAffectsLt                                                            = 416,
    /// PC-AFFECTS-LT-AND-PB
    PcAffectsLtAndPb                                                       = 265,
    /// PC-AFFECTS-PB
    PcAffectsPb                                                            = 2801,
    /// PCM
    Pcm                                                                    = 306,
    /// PDF
    Pdf                                                                    = 2108,
    /// PDU
    Pdu                                                                    = 1320,
    /// PDU-ACTIVATION-ROUTING-GROUP
    PduActivationRoutingGroup                                              = 1401,
    /// PDU-R
    PduR                                                                   = 409,
    /// PDU-TO-FRAME-MAPPING
    PduToFrameMapping                                                      = 2935,
    /// PDU-TRIGGERING
    PduTriggering                                                          = 1019,
    /// PDUR-I-PDU-GROUP
    PdurIPduGroup                                                          = 1636,
    /// PEER
    Peer                                                                   = 1431,
    /// PENDING
    Pending                                                                = 996,
    /// PER-EXECUTABLE
    PerExecutable                                                          = 2845,
    /// PER-INSTANCE-MEMORY
    PerInstanceMemory                                                      = 2242,
    /// PERIODIC-EVENT-TRIGGERING
    PeriodicEventTriggering                                                = 1036,
    /// PERIODIC-RATE-FAST
    PeriodicRateFast                                                       = 2829,
    /// PERIODIC-RATE-MEDIUM
    PeriodicRateMedium                                                     = 167,
    /// PERIODIC-RATE-SLOW
    PeriodicRateSlow                                                       = 1883,
    /// PERSISTENCY-DATA-ELEMENT
    PersistencyDataElement                                                 = 1920,
    /// PERSISTENCY-DEPLOYMENT
    PersistencyDeployment                                                  = 207,
    /// PERSISTENCY-DEPLOYMENT-ELEMENT
    PersistencyDeploymentElement                                           = 1274,
    /// PERSISTENCY-DEPLOYMENT-ELEMENT-TO-CRYPTO-KEY-SLOT-MAPPING
    PersistencyDeploymentElementToCryptoKeySlotMapping                     = 2628,
    /// PERSISTENCY-DEPLOYMENT-TO-CRYPTO-KEY-SLOT-MAPPING
    PersistencyDeploymentToCryptoKeySlotMapping                            = 2025,
    /// PERSISTENCY-DEPLOYMENT-TO-DLT-LOG-CHANNEL-MAPPING
    PersistencyDeploymentToDltLogChannelMapping                            = 1916,
    /// PERSISTENCY-DEPLOYMENT-TO-DLT-LOG-SINK-MAPPING
    PersistencyDeploymentToDltLogSinkMapping                               = 1,
    /// PERSISTENCY-FILE
    PersistencyFile                                                        = 2320,
    /// PERSISTENCY-FILE-ARRAY
    PersistencyFileArray                                                   = 2866,
    /// PERSISTENCY-FILE-ELEMENT
    PersistencyFileElement                                                 = 2253,
    /// PERSISTENCY-FILE-PROXY
    PersistencyFileProxy                                                   = 1724,
    /// PERSISTENCY-FILE-PROXY-INTERFACE
    PersistencyFileProxyInterface                                          = 2903,
    /// PERSISTENCY-FILE-PROXY-TO-FILE-MAPPING
    PersistencyFileProxyToFileMapping                                      = 1762,
    /// PERSISTENCY-FILE-STORAGE
    PersistencyFileStorage                                                 = 1385,
    /// PERSISTENCY-FILE-STORAGE-INTERFACE
    PersistencyFileStorageInterface                                        = 2891,
    /// PERSISTENCY-INTERFACE
    PersistencyInterface                                                   = 2340,
    /// PERSISTENCY-INTERFACE-ELEMENT
    PersistencyInterfaceElement                                            = 809,
    /// PERSISTENCY-KEY-VALUE-DATABASE
    PersistencyKeyValueDatabase                                            = 2542,
    /// PERSISTENCY-KEY-VALUE-DATABASE-INTERFACE
    PersistencyKeyValueDatabaseInterface                                   = 1751,
    /// PERSISTENCY-KEY-VALUE-PAIR
    PersistencyKeyValuePair                                                = 1569,
    /// PERSISTENCY-KEY-VALUE-STORAGE
    PersistencyKeyValueStorage                                             = 1056,
    /// PERSISTENCY-KEY-VALUE-STORAGE-INTERFACE
    PersistencyKeyValueStorageInterface                                    = 644,
    /// PERSISTENCY-PORT-PROTOTYPE-TO-DEPLOYMENT-MAPPING
    PersistencyPortPrototypeToDeploymentMapping                            = 1168,
    /// PERSISTENCY-PORT-PROTOTYPE-TO-FILE-ARRAY-MAPPING
    PersistencyPortPrototypeToFileArrayMapping                             = 1194,
    /// PERSISTENCY-PORT-PROTOTYPE-TO-FILE-STORAGE-MAPPING
    PersistencyPortPrototypeToFileStorageMapping                           = 2171,
    /// PERSISTENCY-PORT-PROTOTYPE-TO-KEY-VALUE-DATABASE-MAPPING
    PersistencyPortPrototypeToKeyValueDatabaseMapping                      = 2764,
    /// PERSISTENCY-PORT-PROTOTYPE-TO-KEY-VALUE-STORAGE-MAPPING
    PersistencyPortPrototypeToKeyValueStorageMapping                       = 74,
    /// PERSISTENCY-REDUNDANCY-HANDLING-SCOPE-DATABASE
    PersistencyRedundancyHandlingScopeDatabase                             = 816,
    /// PERSISTENCY-REDUNDANCY-HANDLING-SCOPE-ELEMENT
    PersistencyRedundancyHandlingScopeElement                              = 1496,
    /// PERSISTENCY-REDUNDANCY-HANDLING-SCOPE-FILE
    PersistencyRedundancyHandlingScopeFile                                 = 304,
    /// PERSISTENCY-REDUNDANCY-HANDLING-SCOPE-KEY
    PersistencyRedundancyHandlingScopeKey                                  = 1627,
    /// PERSISTENCY-REDUNDANCY-HANDLING-SCOPE-STORAGE
    PersistencyRedundancyHandlingScopeStorage                              = 2554,
    /// PERSISTENT
    Persistent                                                             = 643,
    /// PGWIDE
    Pgwide                                                                 = 380,
    /// PHM-ABSTRACT-RECOVERY-NOTIFICATION-INTERFACE
    PhmAbstractRecoveryNotificationInterface                               = 1408,
    /// PHM-ACTION
    PhmAction                                                              = 973,
    /// PHM-ACTION-ITEM
    PhmActionItem                                                          = 1602,
    /// PHM-ACTION-LIST
    PhmActionList                                                          = 824,
    /// PHM-ARBITRATION
    PhmArbitration                                                         = 175,
    /// PHM-CHECKPOINT
    PhmCheckpoint                                                          = 2867,
    /// PHM-CONTRIBUTION-TO-MACHINE-MAPPING
    PhmContributionToMachineMapping                                        = 2318,
    /// PHM-HEALTH-CHANNEL-INTERFACE
    PhmHealthChannelInterface                                              = 1164,
    /// PHM-HEALTH-CHANNEL-RECOVERY-NOTIFICATION-INTERFACE
    PhmHealthChannelRecoveryNotificationInterface                          = 2853,
    /// PHM-HEALTH-CHANNEL-STATUS
    PhmHealthChannelStatus                                                 = 47,
    /// PHM-LOGICAL-EXPRESSION
    PhmLogicalExpression                                                   = 2015,
    /// PHM-RECOVERY-ACTION-INTERFACE
    PhmRecoveryActionInterface                                             = 584,
    /// PHM-RULE
    PhmRule                                                                = 2130,
    /// PHM-SUPERVISED-ENTITY-INTERFACE
    PhmSupervisedEntityInterface                                           = 1635,
    /// PHM-SUPERVISION
    PhmSupervision                                                         = 676,
    /// PHM-SUPERVISION-RECOVERY-NOTIFICATION-INTERFACE
    PhmSupervisionRecoveryNotificationInterface                            = 2892,
    /// PHYSICAL
    Physical                                                               = 1950,
    /// PHYSICAL-ADDRESS
    PhysicalAddress                                                        = 589,
    /// PHYSICAL-CAN-FD
    PhysicalCanFd                                                          = 2186,
    /// PHYSICAL-CHANNEL
    PhysicalChannel                                                        = 2122,
    /// PHYSICAL-DIMENSION
    PhysicalDimension                                                      = 2326,
    /// PHYSICAL-DIMENSION-MAPPING-SET
    PhysicalDimensionMappingSet                                            = 1116,
    /// PL
    Pl                                                                     = 1008,
    /// PLAIN
    Plain                                                                  = 1698,
    /// PLATFORM-ACTION-ITEM
    PlatformActionItem                                                     = 1108,
    /// PLATFORM-HEALTH-MANAGEMENT-CONTRIBUTION
    PlatformHealthManagementContribution                                   = 200,
    /// PLATFORM-HEALTH-MANAGEMENT-INTERFACE
    PlatformHealthManagementInterface                                      = 439,
    /// PLATFORM-MODULE-ENDPOINT-CONFIGURATION
    PlatformModuleEndpointConfiguration                                    = 2617,
    /// PLATFORM-MODULE-ETHERNET-ENDPOINT-CONFIGURATION
    PlatformModuleEthernetEndpointConfiguration                            = 1978,
    /// PLATFORM-PHM-ACTION-ITEM
    PlatformPhmActionItem                                                  = 747,
    /// PNC-MAPPING-IDENT
    PncMappingIdent                                                        = 1509,
    /// PNG
    Png                                                                    = 134,
    /// POLY
    Poly                                                                   = 393,
    /// PORT
    Port                                                                   = 599,
    /// PORT-BLUEPRINT
    PortBlueprint                                                          = 2588,
    /// PORT-ELEMENT-TO-COMMUNICATION-RESOURCE-MAPPING
    PortElementToCommunicationResourceMapping                              = 1359,
    /// PORT-GROUP
    PortGroup                                                              = 95,
    /// PORT-INTERFACE
    PortInterface                                                          = 2450,
    /// PORT-INTERFACE-DEFINITION
    PortInterfaceDefinition                                                = 2745,
    /// PORT-INTERFACE-MAPPING
    PortInterfaceMapping                                                   = 1122,
    /// PORT-INTERFACE-MAPPING-SET
    PortInterfaceMappingSet                                                = 1631,
    /// PORT-INTERFACE-TO-DATA-TYPE-MAPPING
    PortInterfaceToDataTypeMapping                                         = 2508,
    /// PORT-PROTOTYPE
    PortPrototype                                                          = 1483,
    /// PORT-PROTOTYPE-BLUEPRINT
    PortPrototypeBlueprint                                                 = 2744,
    /// POSIX-GROUP
    PosixGroup                                                             = 1020,
    /// POSIX-USER
    PosixUser                                                              = 2440,
    /// POSSIBLE-ERROR-REACTION
    PossibleErrorReaction                                                  = 1644,
    /// POST
    Post                                                                   = 842,
    /// POST-BUILD
    PostBuild                                                              = 86,
    /// POST-BUILD-VARIANT-CRITERION
    PostBuildVariantCriterion                                              = 530,
    /// POST-BUILD-VARIANT-CRITERION-VALUE-SET
    PostBuildVariantCriterionValueSet                                      = 1703,
    /// POWER
    Power                                                                  = 2476,
    /// POWER-WINDOW-TIME
    PowerWindowTime                                                        = 308,
    /// PR-PORT-PROTOTYPE
    PrPortPrototype                                                        = 2590,
    /// PRE--R-4--2
    PreR4_2                                                                = 102,
    /// PRE-COMPILE
    PreCompile                                                             = 1433,
    /// PRE-COMPILE-TIME
    PreCompileTime                                                         = 293,
    /// PRECONFIGURED-CONFIGURATION
    PreconfiguredConfiguration                                             = 709,
    /// PREDEFINED-VARIANT
    PredefinedVariant                                                      = 1908,
    /// PREEMPTABLE
    Preemptable                                                            = 1917,
    /// PRESENTATION-CONTINUOUS
    PresentationContinuous                                                 = 778,
    /// PRESENTATION-DISCRETE
    PresentationDiscrete                                                   = 1400,
    /// PRESHARED-KEY-IDENTITY
    PresharedKeyIdentity                                                   = 1872,
    /// PRIMARY-ECU
    PrimaryEcu                                                             = 1010,
    /// PRIMITIVE
    Primitive                                                              = 948,
    /// PRIMITIVE-ATTRIBUTE-TAILORING
    PrimitiveAttributeTailoring                                            = 668,
    /// PRIO-OCC
    PrioOcc                                                                = 1128,
    /// PRIVATE-KEY
    PrivateKey                                                             = 378,
    /// PROCESS
    Process                                                                = 100,
    /// PROCESS-DESIGN
    ProcessDesign                                                          = 1660,
    /// PROCESS-DESIGN-TO-MACHINE-DESIGN-MAPPING
    ProcessDesignToMachineDesignMapping                                    = 1202,
    /// PROCESS-DESIGN-TO-MACHINE-DESIGN-MAPPING-SET
    ProcessDesignToMachineDesignMappingSet                                 = 928,
    /// PROCESS-EXECUTION-ERROR
    ProcessExecutionError                                                  = 886,
    /// PROCESS-IS-NOT-SELF-TERMINATING
    ProcessIsNotSelfTerminating                                            = 307,
    /// PROCESS-IS-SELF-TERMINATING
    ProcessIsSelfTerminating                                               = 2454,
    /// PROCESS-PHM-ACTION-ITEM
    ProcessPhmActionItem                                                   = 2696,
    /// PROCESS-TO-MACHINE-MAPPING
    ProcessToMachineMapping                                                = 2077,
    /// PROCESS-TO-MACHINE-MAPPING-SET
    ProcessToMachineMappingSet                                             = 2715,
    /// PROCESSING-STYLE-ASYNCHRONOUS
    ProcessingStyleAsynchronous                                            = 2343,
    /// PROCESSING-STYLE-ASYNCHRONOUS-WITH-ERROR
    ProcessingStyleAsynchronousWithError                                   = 2023,
    /// PROCESSING-STYLE-SYNCHRONOUS
    ProcessingStyleSynchronous                                             = 1606,
    /// PROCESSOR
    Processor                                                              = 2748,
    /// PROCESSOR-CORE
    ProcessorCore                                                          = 2530,
    /// PRODUCER
    Producer                                                               = 711,
    /// PROPRIETARY-1
    Proprietary1                                                           = 6,
    /// PROPRIETARY-2
    Proprietary2                                                           = 1687,
    /// PROPULSION-SYSTEM-ACTIVE
    PropulsionSystemActive                                                 = 1780,
    /// PROTECT-LAMP
    ProtectLamp                                                            = 1761,
    /// PROTECTED
    Protected                                                              = 2622,
    /// PROVIDED-AP-SERVICE-INSTANCE
    ProvidedApServiceInstance                                              = 1375,
    /// PROVIDED-DDS-SERVICE-INSTANCE
    ProvidedDdsServiceInstance                                             = 2237,
    /// PROVIDED-SERVICE-INSTANCE
    ProvidedServiceInstance                                                = 1054,
    /// PROVIDED-SERVICE-INSTANCE-TO-SW-CLUSTER-DESIGN-P-PORT-PROTOTYPE-MAPPING
    ProvidedServiceInstanceToSwClusterDesignPPortPrototypeMapping          = 1954,
    /// PROVIDED-SOMEIP-SERVICE-INSTANCE
    ProvidedSomeipServiceInstance                                          = 1622,
    /// PROVIDED-USER-DEFINED-SERVICE-INSTANCE
    ProvidedUserDefinedServiceInstance                                     = 364,
    /// PS
    Ps                                                                     = 2085,
    /// PSK
    Psk                                                                    = 1838,
    /// PSK-IDENTITY-TO-KEY-SLOT-MAPPING
    PskIdentityToKeySlotMapping                                            = 2495,
    /// PT
    Pt                                                                     = 2679,
    /// PTP--IEEE-1588--2002
    PtpIeee1588_2002                                                       = 2637,
    /// PTP--IEEE-1588--2008
    PtpIeee1588_2008                                                       = 1379,
    /// PUBLIC-KEY
    PublicKey                                                              = 1561,
    /// PUBLISHED-INFORMATION
    PublishedInformation                                                   = 1048,
    /// PURE-LOCAL-TIME-BASE
    PureLocalTimeBase                                                      = 1538,
    /// PUT
    Put                                                                    = 2385,
    /// QU
    Qu                                                                     = 2599,
    /// QUEUED
    Queued                                                                 = 900,
    /// QUEUED-RECEIVER-COM-SPEC-PROPS
    QueuedReceiverComSpecProps                                             = 1648,
    /// R-4--2
    R4_2                                                                   = 2598,
    /// R-PORT-PROTOTYPE
    RPortPrototype                                                         = 2932,
    /// RAPID-PROTOTYPING-SCENARIO
    RapidPrototypingScenario                                               = 820,
    /// RAW
    Raw                                                                    = 2474,
    /// RAW-DATA
    RawData                                                                = 1554,
    /// RAW-DATA-STREAM-CLIENT-INTERFACE
    RawDataStreamClientInterface                                           = 51,
    /// RAW-DATA-STREAM-DEPLOYMENT
    RawDataStreamDeployment                                                = 2004,
    /// RAW-DATA-STREAM-GRANT
    RawDataStreamGrant                                                     = 1362,
    /// RAW-DATA-STREAM-GRANT-DESIGN
    RawDataStreamGrantDesign                                               = 1611,
    /// RAW-DATA-STREAM-INTERFACE
    RawDataStreamInterface                                                 = 1732,
    /// RAW-DATA-STREAM-MAPPING
    RawDataStreamMapping                                                   = 1785,
    /// RAW-DATA-STREAM-METHOD-DEPLOYMENT
    RawDataStreamMethodDeployment                                          = 1386,
    /// RAW-DATA-STREAM-SERVER-INTERFACE
    RawDataStreamServerInterface                                           = 1922,
    /// REACTION
    Reaction                                                               = 726,
    /// READ
    Read                                                                   = 1445,
    /// READ-ONLY
    ReadOnly                                                               = 338,
    /// READ-WRITE
    ReadWrite                                                              = 2795,
    /// REBOOT
    Reboot                                                                 = 21,
    /// RECOMMENDED-CONFIGURATION
    RecommendedConfiguration                                               = 2161,
    /// RECORD-VALUE-FIELD
    RecordValueField                                                       = 1117,
    /// RECOVERY-NOTIFICATION
    RecoveryNotification                                                   = 2206,
    /// RECOVERY-NOTIFICATION-TO-P-PORT-PROTOTYPE-MAPPING
    RecoveryNotificationToPPortPrototypeMapping                            = 2162,
    /// RECOVERY-VIA-APPLICATION-ACTION
    RecoveryViaApplicationAction                                           = 2613,
    /// RECOVERY-VIA-APPLICATION-ACTION-TO-CLIENT-SERVER-OPERATION-MAPPING
    RecoveryViaApplicationActionToClientServerOperationMapping             = 2132,
    /// RECT
    Rect                                                                   = 2074,
    /// RED-STOP-LAMP
    RedStopLamp                                                            = 2513,
    /// REDUNDANT
    Redundant                                                              = 2283,
    /// REDUNDANT-PER-ELEMENT
    RedundantPerElement                                                    = 806,
    /// REDUNDANT-PER-KEY
    RedundantPerKey                                                        = 1061,
    /// REF-ALL
    RefAll                                                                 = 2427,
    /// REF-NON-STANDARD
    RefNonStandard                                                         = 1413,
    /// REF-NONE
    RefNone                                                                = 2787,
    /// REFERENCE-TAILORING
    ReferenceTailoring                                                     = 1696,
    /// REFERRABLE
    Referrable                                                             = 1334,
    /// REGULAR
    Regular                                                                = 630,
    /// REJECT
    Reject                                                                 = 2558,
    /// RELIABLE
    Reliable                                                               = 1105,
    /// REMOVE
    Remove                                                                 = 406,
    /// REPETITIVE-EOC
    RepetitiveEoc                                                          = 2782,
    /// REPLACE
    Replace                                                                = 845,
    /// REPLACE-BY-TIMEOUT-SUBSTITUTION-VALUE
    ReplaceByTimeoutSubstitutionValue                                      = 2083,
    /// REPORT
    Report                                                                 = 2492,
    /// REPORT-AFTER-INIT
    ReportAfterInit                                                        = 379,
    /// REPORT-BEFORE-INIT
    ReportBeforeInit                                                       = 1308,
    /// REPORT-DTC-RECORD-INFORMATION-ON-DTC-STATUS-CHANGE
    ReportDtcRecordInformationOnDtcStatusChange                            = 1863,
    /// REPORT-MOST-RECENT-DTC-ON-STATUS-CHANGE
    ReportMostRecentDtcOnStatusChange                                      = 343,
    /// REPORTING-IN-CHRONLOGICAL-ORDER-OLDEST-FIRST
    ReportingInChronlogicalOrderOldestFirst                                = 1748,
    /// REPORTING-IN-CHRONOLOGICAL-ORDER-OLDEST-FIRST
    ReportingInChronologicalOrderOldestFirst                               = 2254,
    /// REPORTS-EXECUTION-STATE
    ReportsExecutionState                                                  = 885,
    /// REQUEST
    Request                                                                = 979,
    /// REQUEST-CALLBACK-TYPE-MANUFACTURER
    RequestCallbackTypeManufacturer                                        = 1556,
    /// REQUEST-CALLBACK-TYPE-SUPPLIER
    RequestCallbackTypeSupplier                                            = 1632,
    /// REQUEST-NO-RETURN
    RequestNoReturn                                                        = 137,
    /// REQUIRED-AP-SERVICE-INSTANCE
    RequiredApServiceInstance                                              = 113,
    /// REQUIRED-DDS-SERVICE-INSTANCE
    RequiredDdsServiceInstance                                             = 2115,
    /// REQUIRED-SERVICE-INSTANCE-TO-SW-CLUSTER-DESIGN-R-PORT-PROTOTYPE-MAPPING
    RequiredServiceInstanceToSwClusterDesignRPortPrototypeMapping          = 571,
    /// REQUIRED-SOMEIP-SERVICE-INSTANCE
    RequiredSomeipServiceInstance                                          = 250,
    /// REQUIRED-USER-DEFINED-SERVICE-INSTANCE
    RequiredUserDefinedServiceInstance                                     = 2408,
    /// REQUIRES-CALLBACK-EXECUTION
    RequiresCallbackExecution                                              = 788,
    /// RES-AXIS
    ResAxis                                                                = 1028,
    /// RESET-ECU
    ResetEcu                                                               = 2155,
    /// RESET-MACHINE
    ResetMachine                                                           = 1521,
    /// RESET-MCU
    ResetMcu                                                               = 2028,
    /// RESET-VM
    ResetVm                                                                = 642,
    /// RESOURCE-CONSUMPTION
    ResourceConsumption                                                    = 1330,
    /// RESOURCE-GROUP
    ResourceGroup                                                          = 1595,
    /// RESPOND-AFTER-RESET
    RespondAfterReset                                                      = 917,
    /// RESPOND-BEFORE-RESET
    RespondBeforeReset                                                     = 1654,
    /// RESPONSE
    Response                                                               = 2400,
    /// RESPONSE-SYNCHRONIZATION
    ResponseSynchronization                                                = 470,
    /// REST-ABSTRACT-ENDPOINT
    RestAbstractEndpoint                                                   = 2904,
    /// REST-ABSTRACT-NUMERICAL-PROPERTY-DEF
    RestAbstractNumericalPropertyDef                                       = 221,
    /// REST-ABSTRACT-PROPERTY-DEF
    RestAbstractPropertyDef                                                = 2219,
    /// REST-ARRAY-PROPERTY-DEF
    RestArrayPropertyDef                                                   = 1398,
    /// REST-BOOLEAN-PROPERTY-DEF
    RestBooleanPropertyDef                                                 = 2563,
    /// REST-ELEMENT-DEF
    RestElementDef                                                         = 1681,
    /// REST-ENDPOINT-DELETE
    RestEndpointDelete                                                     = 2157,
    /// REST-ENDPOINT-GET
    RestEndpointGet                                                        = 2416,
    /// REST-ENDPOINT-POST
    RestEndpointPost                                                       = 2138,
    /// REST-ENDPOINT-PUT
    RestEndpointPut                                                        = 2113,
    /// REST-HTTP-PORT-PROTOTYPE-MAPPING
    RestHttpPortPrototypeMapping                                           = 2000,
    /// REST-INTEGER-PROPERTY-DEF
    RestIntegerPropertyDef                                                 = 1562,
    /// REST-NUMBER-PROPERTY-DEF
    RestNumberPropertyDef                                                  = 1023,
    /// REST-OBJECT-REF
    RestObjectRef                                                          = 2529,
    /// REST-PRIMITIVE-PROPERTY-DEF
    RestPrimitivePropertyDef                                               = 2096,
    /// REST-RESOURCE-DEF
    RestResourceDef                                                        = 164,
    /// REST-SERVICE-INTERFACE
    RestServiceInterface                                                   = 2089,
    /// REST-STRING-PROPERTY-DEF
    RestStringPropertyDef                                                  = 1589,
    /// RESTART
    Restart                                                                = 1106,
    /// RESTART-APPLICATION
    RestartApplication                                                     = 1679,
    /// RES_AXIS
    Resaxis                                                                = 716,
    /// RETURN-ON-EVENT-CLEARED
    ReturnOnEventCleared                                                   = 400,
    /// RETURN-ON-EVENT-STOPPED
    ReturnOnEventStopped                                                   = 850,
    /// RETURN-VALUE-PROVIDED
    ReturnValueProvided                                                    = 2595,
    /// RIGHT
    Right                                                                  = 1441,
    /// RM
    Rm                                                                     = 289,
    /// RN
    Rn                                                                     = 688,
    /// RO
    Ro                                                                     = 2439,
    /// ROLL-BACK
    RollBack                                                               = 1790,
    /// ROOT-SW-CLUSTER-DESIGN-COMPONENT-PROTOTYPE
    RootSwClusterDesignComponentPrototype                                  = 1865,
    /// ROOT-SW-COMPONENT-PROTOTYPE
    RootSwComponentPrototype                                               = 124,
    /// ROOT-SW-COMPOSITION-PROTOTYPE
    RootSwCompositionPrototype                                             = 2818,
    /// ROTATE-180
    Rotate180                                                              = 287,
    /// ROTATE-180-LIMIT-TO-TEXT
    Rotate180LimitToText                                                   = 777,
    /// ROTATE-90-CCW
    Rotate90Ccw                                                            = 596,
    /// ROTATE-90-CCW-FIT-TO-TEXT
    Rotate90CcwFitToText                                                   = 672,
    /// ROTATE-90-CCW-LIMIT-TO-TEXT
    Rotate90CcwLimitToText                                                 = 1736,
    /// ROTATE-90-CW
    Rotate90Cw                                                             = 1096,
    /// ROTATE-90-CW-FIT-TO-TEXT
    Rotate90CwFitToText                                                    = 2606,
    /// ROTATE-90-CW-LIMIT-TO-TEXT
    Rotate90CwLimitToText                                                  = 2849,
    /// ROUGH-ESTIMATE-HEAP-USAGE
    RoughEstimateHeapUsage                                                 = 2118,
    /// ROUGH-ESTIMATE-OF-EXECUTION-TIME
    RoughEstimateOfExecutionTime                                           = 1768,
    /// ROUGH-ESTIMATE-STACK-USAGE
    RoughEstimateStackUsage                                                = 2509,
    /// ROUTER
    Router                                                                 = 2652,
    /// ROUTER-ADVERTISEMENT
    RouterAdvertisement                                                    = 2819,
    /// RPT-COMPONENT
    RptComponent                                                           = 1923,
    /// RPT-CONTAINER
    RptContainer                                                           = 1879,
    /// RPT-ENABLER-RAM
    RptEnablerRam                                                          = 1955,
    /// RPT-ENABLER-RAM-AND-ROM
    RptEnablerRamAndRom                                                    = 1678,
    /// RPT-ENABLER-ROM
    RptEnablerRom                                                          = 2282,
    /// RPT-EXECUTABLE-ENTITY
    RptExecutableEntity                                                    = 1776,
    /// RPT-EXECUTABLE-ENTITY-EVENT
    RptExecutableEntityEvent                                               = 935,
    /// RPT-EXECUTION-CONTEXT
    RptExecutionContext                                                    = 1493,
    /// RPT-LEVEL-1
    RptLevel1                                                              = 2822,
    /// RPT-LEVEL-2
    RptLevel2                                                              = 1539,
    /// RPT-LEVEL-3
    RptLevel3                                                              = 1279,
    /// RPT-PROFILE
    RptProfile                                                             = 2784,
    /// RPT-SERVICE-POINT
    RptServicePoint                                                        = 1132,
    /// RSA
    Rsa                                                                    = 1973,
    /// RTE-EVENT
    RteEvent                                                               = 2841,
    /// RTE-EVENT-IN-COMPOSITION-SEPARATION
    RteEventInCompositionSeparation                                        = 2421,
    /// RTE-EVENT-IN-COMPOSITION-TO-OS-TASK-PROXY-MAPPING
    RteEventInCompositionToOsTaskProxyMapping                              = 2116,
    /// RTE-EVENT-IN-SYSTEM-SEPARATION
    RteEventInSystemSeparation                                             = 1905,
    /// RTE-EVENT-IN-SYSTEM-TO-OS-TASK-PROXY-MAPPING
    RteEventInSystemToOsTaskProxyMapping                                   = 1222,
    /// RTPGE
    Rtpge                                                                  = 932,
    /// RU
    Ru                                                                     = 2342,
    /// RULE
    Rule                                                                   = 1266,
    /// RUN-CONTINUOUS
    RunContinuous                                                          = 17,
    /// RUN-ONCE
    RunOnce                                                                = 1326,
    /// RUNNABLE-ENTITY
    RunnableEntity                                                         = 706,
    /// RUNNABLE-ENTITY-ACTIVATED
    RunnableEntityActivated                                                = 2792,
    /// RUNNABLE-ENTITY-GROUP
    RunnableEntityGroup                                                    = 2830,
    /// RUNNABLE-ENTITY-STARTED
    RunnableEntityStarted                                                  = 1389,
    /// RUNNABLE-ENTITY-TERMINATED
    RunnableEntityTerminated                                               = 2280,
    /// RUNNABLE-ENTITY-VARIABLE-ACCESS
    RunnableEntityVariableAccess                                           = 993,
    /// RUNTIME-ERROR
    RuntimeError                                                           = 12,
    /// RUST
    Rust                                                                   = 2378,
    /// RW
    Rw                                                                     = 1535,
    /// RX-TRIGGER
    RxTrigger                                                              = 1981,
    /// SA
    Sa                                                                     = 1089,
    /// SAE-J-1939--73
    SaeJ1939_73                                                            = 1708,
    /// SAE-J-2012--DA
    SaeJ2012Da                                                             = 1175,
    /// SAFETY
    Safety                                                                 = 11,
    /// SATURATE
    Saturate                                                               = 2855,
    /// SCHEDULE-VARIANT-1
    ScheduleVariant1                                                       = 1155,
    /// SCHEDULE-VARIANT-2
    ScheduleVariant2                                                       = 2546,
    /// SCHEDULE-VARIANT-3
    ScheduleVariant3                                                       = 26,
    /// SCHEDULE-VARIANT-4
    ScheduleVariant4                                                       = 776,
    /// SCHEDULE-VARIANT-5
    ScheduleVariant5                                                       = 2541,
    /// SCHEDULE-VARIANT-6
    ScheduleVariant6                                                       = 1347,
    /// SCHEDULE-VARIANT-7
    ScheduleVariant7                                                       = 187,
    /// SCHEDULED
    Scheduled                                                              = 1990,
    /// SD
    Sd                                                                     = 2662,
    /// SDG-ABSTRACT-FOREIGN-REFERENCE
    SdgAbstractForeignReference                                            = 2862,
    /// SDG-ABSTRACT-PRIMITIVE-ATTRIBUTE
    SdgAbstractPrimitiveAttribute                                          = 467,
    /// SDG-AGGREGATION-WITH-VARIATION
    SdgAggregationWithVariation                                            = 1540,
    /// SDG-ATTRIBUTE
    SdgAttribute                                                           = 2943,
    /// SDG-CAPTION
    SdgCaption                                                             = 1743,
    /// SDG-CLASS
    SdgClass                                                               = 502,
    /// SDG-DEF
    SdgDef                                                                 = 1065,
    /// SDG-FOREIGN-REFERENCE
    SdgForeignReference                                                    = 1771,
    /// SDG-FOREIGN-REFERENCE-WITH-VARIATION
    SdgForeignReferenceWithVariation                                       = 1927,
    /// SDG-PRIMITIVE-ATTRIBUTE
    SdgPrimitiveAttribute                                                  = 1750,
    /// SDG-PRIMITIVE-ATTRIBUTE-WITH-VARIATION
    SdgPrimitiveAttributeWithVariation                                     = 1820,
    /// SDG-REFERENCE
    SdgReference                                                           = 335,
    /// SDG-TAILORING
    SdgTailoring                                                           = 2812,
    /// SEARCH-FOR-ALL
    SearchForAll                                                           = 497,
    /// SEARCH-FOR-ALL-INSTANCES
    SearchForAllInstances                                                  = 82,
    /// SEARCH-FOR-ANY
    SearchForAny                                                           = 705,
    /// SEARCH-FOR-ID
    SearchForId                                                            = 2119,
    /// SEARCH-FOR-SPECIFIC-INSTANCE
    SearchForSpecificInstance                                              = 241,
    /// SEC-OC-CRYPTO-SERVICE-MAPPING
    SecOcCryptoServiceMapping                                              = 1924,
    /// SEC-OC-DEPLOYMENT
    SecOcDeployment                                                        = 2463,
    /// SEC-OC-JOB-MAPPING
    SecOcJobMapping                                                        = 1183,
    /// SEC-OC-JOB-REQUIREMENT
    SecOcJobRequirement                                                    = 2751,
    /// SEC-OC-SECURE-COM-PROPS
    SecOcSecureComProps                                                    = 2088,
    /// SECOND-TO-FIRST
    SecondToFirst                                                          = 1434,
    /// SECONDARY-ECU
    SecondaryEcu                                                           = 1740,
    /// SECRET-SEED
    SecretSeed                                                             = 2014,
    /// SECTION-NAME-PREFIX
    SectionNamePrefix                                                      = 2311,
    /// SECURE-COM-PROPS
    SecureComProps                                                         = 2872,
    /// SECURE-COM-PROPS-SET
    SecureComPropsSet                                                      = 487,
    /// SECURE-COMMUNICATION-AUTHENTICATION-PROPS
    SecureCommunicationAuthenticationProps                                 = 554,
    /// SECURE-COMMUNICATION-DEPLOYMENT
    SecureCommunicationDeployment                                          = 365,
    /// SECURE-COMMUNICATION-FRESHNESS-PROPS
    SecureCommunicationFreshnessProps                                      = 512,
    /// SECURE-COMMUNICATION-PROPS-SET
    SecureCommunicationPropsSet                                            = 1030,
    /// SECURE-ON-BOARD-COMMUNICATION
    SecureOnBoardCommunication                                             = 315,
    /// SECURE-ON-BOARD-COMMUNICATION-NEEDS
    SecureOnBoardCommunicationNeeds                                        = 215,
    /// SECURED-I-PDU
    SecuredIPdu                                                            = 1753,
    /// SECURED-PDU-HEADER-08-BIT
    SecuredPduHeader08Bit                                                  = 1534,
    /// SECURED-PDU-HEADER-16-BIT
    SecuredPduHeader16Bit                                                  = 2915,
    /// SECURED-PDU-HEADER-32-BIT
    SecuredPduHeader32Bit                                                  = 76,
    /// SECURITY
    Security                                                               = 1472,
    /// SECURITY-CONNECTIVITY-ASSOCIATION
    SecurityConnectivityAssociation                                        = 1646,
    /// SECURITY-EVENT-AGGREGATION-FILTER
    SecurityEventAggregationFilter                                         = 1411,
    /// SECURITY-EVENT-CONTEXT-DATA-DEFINITION
    SecurityEventContextDataDefinition                                     = 2756,
    /// SECURITY-EVENT-CONTEXT-DATA-ELEMENT
    SecurityEventContextDataElement                                        = 1079,
    /// SECURITY-EVENT-CONTEXT-MAPPING
    SecurityEventContextMapping                                            = 2839,
    /// SECURITY-EVENT-CONTEXT-MAPPING-APPLICATION
    SecurityEventContextMappingApplication                                 = 2127,
    /// SECURITY-EVENT-CONTEXT-MAPPING-BSW-MODULE
    SecurityEventContextMappingBswModule                                   = 1268,
    /// SECURITY-EVENT-CONTEXT-MAPPING-COMM-CONNECTOR
    SecurityEventContextMappingCommConnector                               = 1420,
    /// SECURITY-EVENT-CONTEXT-MAPPING-FUNCTIONAL-CLUSTER
    SecurityEventContextMappingFunctionalCluster                           = 1764,
    /// SECURITY-EVENT-CONTEXT-PROPS
    SecurityEventContextProps                                              = 2776,
    /// SECURITY-EVENT-DEFINITION
    SecurityEventDefinition                                                = 930,
    /// SECURITY-EVENT-FILTER-CHAIN
    SecurityEventFilterChain                                               = 1412,
    /// SECURITY-EVENT-MAPPING
    SecurityEventMapping                                                   = 1593,
    /// SECURITY-EVENT-ONE-EVERY-N-FILTER
    SecurityEventOneEveryNFilter                                           = 2668,
    /// SECURITY-EVENT-REPORT-INSTANCE-DEFINITION
    SecurityEventReportInstanceDefinition                                  = 2889,
    /// SECURITY-EVENT-REPORT-INSTANCE-VALUE
    SecurityEventReportInstanceValue                                       = 2192,
    /// SECURITY-EVENT-REPORT-INTERFACE
    SecurityEventReportInterface                                           = 1040,
    /// SECURITY-EVENT-REPORT-TO-SECURITY-EVENT-DEFINITION-MAPPING
    SecurityEventReportToSecurityEventDefinitionMapping                    = 477,
    /// SECURITY-EVENT-STATE-FILTER
    SecurityEventStateFilter                                               = 1591,
    /// SECURITY-EVENT-THRESHOLD-FILTER
    SecurityEventThresholdFilter                                           = 1240,
    /// SELECTED
    Selected                                                               = 1511,
    /// SENDER-RECEIVER-INTERFACE
    SenderReceiverInterface                                                = 1555,
    /// SENSOR-ACTUATOR-SW-COMPONENT-TYPE
    SensorActuatorSwComponentType                                          = 538,
    /// SENT-TAGGED
    SentTagged                                                             = 2479,
    /// SENT-UNTAGGED
    SentUntagged                                                           = 103,
    /// SERIALIZATION-TECHNOLOGY
    SerializationTechnology                                                = 1287,
    /// SERIALIZER
    Serializer                                                             = 953,
    /// SERVER-AUTHENTICATE
    ServerAuthenticate                                                     = 2224,
    /// SERVER-CALL-POINT
    ServerCallPoint                                                        = 353,
    /// SERVER-COM-SPEC-PROPS
    ServerComSpecProps                                                     = 1513,
    /// SERVER-DECRYPT
    ServerDecrypt                                                          = 1342,
    /// SERVER-ENCRYPT
    ServerEncrypt                                                          = 1487,
    /// SERVER-MAC-GENERATE
    ServerMacGenerate                                                      = 1024,
    /// SERVER-MAC-VERIFY
    ServerMacVerify                                                        = 655,
    /// SERVER-VERIFY
    ServerVerify                                                           = 1586,
    /// SERVICE-DISCOVERY
    ServiceDiscovery                                                       = 2594,
    /// SERVICE-EVENT-DEPLOYMENT
    ServiceEventDeployment                                                 = 297,
    /// SERVICE-FIELD-DEPLOYMENT
    ServiceFieldDeployment                                                 = 2911,
    /// SERVICE-INSTANCE-COLLECTION-SET
    ServiceInstanceCollectionSet                                           = 1962,
    /// SERVICE-INSTANCE-TO-APPLICATION-ENDPOINT-MAPPING
    ServiceInstanceToApplicationEndpointMapping                            = 138,
    /// SERVICE-INSTANCE-TO-MACHINE-MAPPING
    ServiceInstanceToMachineMapping                                        = 1787,
    /// SERVICE-INSTANCE-TO-PORT-PROTOTYPE-MAPPING
    ServiceInstanceToPortPrototypeMapping                                  = 2600,
    /// SERVICE-INSTANCE-TO-SIGNAL-MAPPING
    ServiceInstanceToSignalMapping                                         = 1725,
    /// SERVICE-INSTANCE-TO-SIGNAL-MAPPING-SET
    ServiceInstanceToSignalMappingSet                                      = 1996,
    /// SERVICE-INSTANCE-TO-SW-CLUSTER-DESIGN-PORT-PROTOTYPE-MAPPING
    ServiceInstanceToSwClusterDesignPortPrototypeMapping                   = 2523,
    /// SERVICE-INTERFACE
    ServiceInterface                                                       = 2821,
    /// SERVICE-INTERFACE-APPLICATION-ERROR-MAPPING
    ServiceInterfaceApplicationErrorMapping                                = 2238,
    /// SERVICE-INTERFACE-DEPLOYMENT
    ServiceInterfaceDeployment                                             = 2957,
    /// SERVICE-INTERFACE-DEPLOYMENT-ELEMENT
    ServiceInterfaceDeploymentElement                                      = 2322,
    /// SERVICE-INTERFACE-ELEMENT-MAPPING
    ServiceInterfaceElementMapping                                         = 756,
    /// SERVICE-INTERFACE-ELEMENT-SECURE-COM-CONFIG
    ServiceInterfaceElementSecureComConfig                                 = 2671,
    /// SERVICE-INTERFACE-EVENT-MAPPING
    ServiceInterfaceEventMapping                                           = 867,
    /// SERVICE-INTERFACE-FIELD-MAPPING
    ServiceInterfaceFieldMapping                                           = 351,
    /// SERVICE-INTERFACE-MAPPING
    ServiceInterfaceMapping                                                = 2856,
    /// SERVICE-INTERFACE-MAPPING-SET
    ServiceInterfaceMappingSet                                             = 658,
    /// SERVICE-INTERFACE-METHOD-MAPPING
    ServiceInterfaceMethodMapping                                          = 2302,
    /// SERVICE-INTERFACE-PEDIGREE
    ServiceInterfacePedigree                                               = 2361,
    /// SERVICE-INTERFACE-TRIGGER-MAPPING
    ServiceInterfaceTriggerMapping                                         = 573,
    /// SERVICE-METHOD-DEPLOYMENT
    ServiceMethodDeployment                                                = 2505,
    /// SERVICE-NEEDS
    ServiceNeeds                                                           = 42,
    /// SERVICE-ONLY
    ServiceOnly                                                            = 2144,
    /// SERVICE-PROXY-SW-COMPONENT-TYPE
    ServiceProxySwComponentType                                            = 1982,
    /// SERVICE-SW-COMPONENT-TYPE
    ServiceSwComponentType                                                 = 460,
    /// SERVICE-TIMING
    ServiceTiming                                                          = 1467,
    /// SESSION-HANDLING-ACTIVE
    SessionHandlingActive                                                  = 804,
    /// SESSION-HANDLING-INACTIVE
    SessionHandlingInactive                                                = 2016,
    /// SETTER
    Setter                                                                 = 2939,
    /// SG
    Sg                                                                     = 2707,
    /// SH
    Sh                                                                     = 1339,
    /// SHARED
    Shared                                                                 = 361,
    /// SHARED-VLAN-LEARNING
    SharedVlanLearning                                                     = 2442,
    /// SHORT-HEADER
    ShortHeader                                                            = 2073,
    /// SHOW-ALIAS-NAME
    ShowAliasName                                                          = 927,
    /// SHOW-CATEGORY
    ShowCategory                                                           = 2482,
    /// SHOW-CONTENT
    ShowContent                                                            = 590,
    /// SHOW-LONG-NAME
    ShowLongName                                                           = 638,
    /// SHOW-NUMBER
    ShowNumber                                                             = 321,
    /// SHOW-PAGE
    ShowPage                                                               = 2036,
    /// SHOW-SEE
    ShowSee                                                                = 1894,
    /// SHOW-SHORT-NAME
    ShowShortName                                                          = 1516,
    /// SHOW-TYPE
    ShowType                                                               = 1633,
    /// SI
    Si                                                                     = 93,
    /// SIDES
    Sides                                                                  = 1502,
    /// SIGN
    Sign                                                                   = 781,
    /// SIGN-WITH-ORIGIN-AUTHENTICATION
    SignWithOriginAuthentication                                           = 2354,
    /// SIGNAL-BASED
    SignalBased                                                            = 513,
    /// SIGNAL-BASED-EVENT-DEPLOYMENT
    SignalBasedEventDeployment                                             = 2384,
    /// SIGNAL-BASED-EVENT-ELEMENT-TO-I-SIGNAL-TRIGGERING-MAPPING
    SignalBasedEventElementToISignalTriggeringMapping                      = 216,
    /// SIGNAL-BASED-FIELD-DEPLOYMENT
    SignalBasedFieldDeployment                                             = 2139,
    /// SIGNAL-BASED-FIELD-TO-I-SIGNAL-TRIGGERING-MAPPING
    SignalBasedFieldToISignalTriggeringMapping                             = 2655,
    /// SIGNAL-BASED-FIRE-AND-FORGET-METHOD-TO-I-SIGNAL-TRIGGERING-MAPPING
    SignalBasedFireAndForgetMethodToISignalTriggeringMapping               = 673,
    /// SIGNAL-BASED-METHOD-DEPLOYMENT
    SignalBasedMethodDeployment                                            = 972,
    /// SIGNAL-BASED-METHOD-TO-I-SIGNAL-TRIGGERING-MAPPING
    SignalBasedMethodToISignalTriggeringMapping                            = 2661,
    /// SIGNAL-BASED-SERVICE-INTERFACE-DEPLOYMENT
    SignalBasedServiceInterfaceDeployment                                  = 2724,
    /// SIGNAL-BASED-TRIGGER-TO-I-SIGNAL-TRIGGERING-MAPPING
    SignalBasedTriggerToISignalTriggeringMapping                           = 1193,
    /// SIGNAL-SERVICE-TRANSLATION-ELEMENT-PROPS
    SignalServiceTranslationElementProps                                   = 2458,
    /// SIGNAL-SERVICE-TRANSLATION-EVENT-PROPS
    SignalServiceTranslationEventProps                                     = 647,
    /// SIGNAL-SERVICE-TRANSLATION-PROPS
    SignalServiceTranslationProps                                          = 2431,
    /// SIGNAL-SERVICE-TRANSLATION-PROPS-SET
    SignalServiceTranslationPropsSet                                       = 2678,
    /// SIGNATURE
    Signature                                                              = 1043,
    /// SILENT
    Silent                                                                 = 2303,
    /// SIMULATED-EXECUTION-TIME
    SimulatedExecutionTime                                                 = 2223,
    /// SINGLE
    Single                                                                 = 226,
    /// SINGLE-CORE-REENTRANT
    SingleCoreReentrant                                                    = 1145,
    /// SINGLE-LANGUAGE-REFERRABLE
    SingleLanguageReferrable                                               = 2079,
    /// SINGLE-OCCURRENCE
    SingleOccurrence                                                       = 749,
    /// SK
    Sk                                                                     = 663,
    /// SL
    Sl                                                                     = 2705,
    /// SLAVE
    Slave                                                                  = 2936,
    /// SLAVE-ACTIVE
    SlaveActive                                                            = 2953,
    /// SLAVE-PASSIVE
    SlavePassive                                                           = 2466,
    /// SLOPPY
    Sloppy                                                                 = 1013,
    /// SLOW-FLASHING-MODE
    SlowFlashingMode                                                       = 1219,
    /// SLP
    Slp                                                                    = 2359,
    /// SM
    Sm                                                                     = 29,
    /// SM-INTERACTS-WITH-NM-MAPPING
    SmInteractsWithNmMapping                                               = 334,
    /// SMPTE-338
    Smpte338                                                               = 414,
    /// SN
    Sn                                                                     = 682,
    /// SO
    So                                                                     = 1134,
    /// SO-AD-ROUTING-GROUP
    SoAdRoutingGroup                                                       = 1692,
    /// SO-CON-I-PDU-IDENTIFIER
    SoConIPduIdentifier                                                    = 853,
    /// SOCKET-ADDRESS
    SocketAddress                                                          = 2226,
    /// SOCKET-CONNECTION-BUNDLE
    SocketConnectionBundle                                                 = 2657,
    /// SOCKET-CONNECTION-IPDU-IDENTIFIER-SET
    SocketConnectionIpduIdentifierSet                                      = 2608,
    /// SOFTWARE-ACTIVATION-DEPENDENCY
    SoftwareActivationDependency                                           = 1735,
    /// SOFTWARE-CLUSTER
    SoftwareCluster                                                        = 318,
    /// SOFTWARE-CLUSTER-DESIGN
    SoftwareClusterDesign                                                  = 494,
    /// SOFTWARE-CLUSTER-DIAGNOSTIC-DEPLOYMENT-PROPS
    SoftwareClusterDiagnosticDeploymentProps                               = 1205,
    /// SOFTWARE-CLUSTER-REQUIREMENT
    SoftwareClusterRequirement                                             = 2842,
    /// SOFTWARE-PACKAGE
    SoftwarePackage                                                        = 2488,
    /// SOFTWARE-PACKAGE-STEP
    SoftwarePackageStep                                                    = 667,
    /// SOMEIP
    Someip                                                                 = 2367,
    /// SOMEIP-DATA-PROTOTYPE-TRANSFORMATION-PROPS
    SomeipDataPrototypeTransformationProps                                 = 1476,
    /// SOMEIP-EVENT
    SomeipEvent                                                            = 727,
    /// SOMEIP-EVENT-DEPLOYMENT
    SomeipEventDeployment                                                  = 1568,
    /// SOMEIP-EVENT-GROUP
    SomeipEventGroup                                                       = 1088,
    /// SOMEIP-FIELD
    SomeipField                                                            = 1912,
    /// SOMEIP-FIELD-DEPLOYMENT
    SomeipFieldDeployment                                                  = 1309,
    /// SOMEIP-METHOD
    SomeipMethod                                                           = 2704,
    /// SOMEIP-METHOD-DEPLOYMENT
    SomeipMethodDeployment                                                 = 834,
    /// SOMEIP-PROVIDED-EVENT-GROUP
    SomeipProvidedEventGroup                                               = 2217,
    /// SOMEIP-REMOTE-MULTICAST-CONFIG
    SomeipRemoteMulticastConfig                                            = 1263,
    /// SOMEIP-REMOTE-UNICAST-CONFIG
    SomeipRemoteUnicastConfig                                              = 2178,
    /// SOMEIP-REQUIRED-EVENT-GROUP
    SomeipRequiredEventGroup                                               = 27,
    /// SOMEIP-SD-CLIENT-EVENT-GROUP-TIMING-CONFIG
    SomeipSdClientEventGroupTimingConfig                                   = 767,
    /// SOMEIP-SD-CLIENT-SERVICE-INSTANCE-CONFIG
    SomeipSdClientServiceInstanceConfig                                    = 780,
    /// SOMEIP-SD-SERVER-EVENT-GROUP-TIMING-CONFIG
    SomeipSdServerEventGroupTimingConfig                                   = 713,
    /// SOMEIP-SD-SERVER-SERVICE-INSTANCE-CONFIG
    SomeipSdServerServiceInstanceConfig                                    = 2151,
    /// SOMEIP-SERVICE-INSTANCE-TO-MACHINE-MAPPING
    SomeipServiceInstanceToMachineMapping                                  = 1671,
    /// SOMEIP-SERVICE-INTERFACE
    SomeipServiceInterface                                                 = 313,
    /// SOMEIP-SERVICE-INTERFACE-DEPLOYMENT
    SomeipServiceInterfaceDeployment                                       = 813,
    /// SOMEIP-TP-CHANNEL
    SomeipTpChannel                                                        = 2603,
    /// SOMEIP-TP-CONFIG
    SomeipTpConfig                                                         = 223,
    /// SOMEIP-TRANSFORMATION-PROPS
    SomeipTransformationProps                                              = 1804,
    /// SOVD-ABSTRACT-COMPONENT-DESIGN
    SovdAbstractComponentDesign                                            = 1354,
    /// SOVD-ABSTRACT-CONTRIBUTING-ENTITY
    SovdAbstractContributingEntity                                         = 2200,
    /// SOVD-APP-DESIGN
    SovdAppDesign                                                          = 1942,
    /// SOVD-COMPONENT-DESIGN
    SovdComponentDesign                                                    = 327,
    /// SOVD-FUNCTIONAL-CLUSTER-DESIGN
    SovdFunctionalClusterDesign                                            = 2687,
    /// SOVD-GATEWAY-DESIGN
    SovdGatewayDesign                                                      = 1657,
    /// SOVD-GATEWAY-INSTANTIATION
    SovdGatewayInstantiation                                               = 1177,
    /// SOVD-MODULE-INSTANTIATION
    SovdModuleInstantiation                                                = 841,
    /// SOVD-SERVER-DESIGN
    SovdServerDesign                                                       = 1051,
    /// SOVD-SERVER-INSTANTIATION
    SovdServerInstantiation                                                = 2040,
    /// SOVD-SUB-COMPONENT-DESIGN
    SovdSubComponentDesign                                                 = 1722,
    /// SOVD-SYSTEM-DESIGN
    SovdSystemDesign                                                       = 1357,
    /// SPEC-ELEMENT-REFERENCE
    SpecElementReference                                                   = 1414,
    /// SPEC-ELEMENT-SCOPE
    SpecElementScope                                                       = 257,
    /// SPECIFICATION-DOCUMENT-SCOPE
    SpecificationDocumentScope                                             = 2734,
    /// SPORADIC-EVENT-TRIGGERING
    SporadicEventTriggering                                                = 2543,
    /// SQ
    Sq                                                                     = 2153,
    /// SR
    Sr                                                                     = 958,
    /// SRGB
    Srgb                                                                   = 2048,
    /// SS
    Ss                                                                     = 851,
    /// SSDP
    Ssdp                                                                   = 210,
    /// ST
    St                                                                     = 1523,
    /// STACK-USAGE
    StackUsage                                                             = 629,
    /// STANDARD
    Standard                                                               = 2443,
    /// STANDARD-PORT
    StandardPort                                                           = 1734,
    /// START
    Start                                                                  = 1033,
    /// START-FROM-BEGINNING
    StartFromBeginning                                                     = 2717,
    /// START-ON-BOOT
    StartOnBoot                                                            = 625,
    /// STARTUP-CONFIG
    StartupConfig                                                          = 2625,
    /// STARTUP-CONFIG-SET
    StartupConfigSet                                                       = 211,
    /// STATE-CLIENT-INTERFACE
    StateClientInterface                                                   = 1629,
    /// STATE-DEPENDENT-FIREWALL
    StateDependentFirewall                                                 = 2218,
    /// STATE-MANAGEMEN-PHM-ERROR-INTERFACE
    StateManagemenPhmErrorInterface                                        = 1162,
    /// STATE-MANAGEMENT-ACTION-ITEM
    StateManagementActionItem                                              = 600,
    /// STATE-MANAGEMENT-ACTION-LIST
    StateManagementActionList                                              = 1440,
    /// STATE-MANAGEMENT-DIAG-TRIGGER-INTERFACE
    StateManagementDiagTriggerInterface                                    = 664,
    /// STATE-MANAGEMENT-EM-ERROR-INTERFACE
    StateManagementEmErrorInterface                                        = 2062,
    /// STATE-MANAGEMENT-ENTER-SUSPEND-TO-RAM-ACTION-ITEM
    StateManagementEnterSuspendToRamActionItem                             = 421,
    /// STATE-MANAGEMENT-ENTER-SUSPEND-TO-RAM-OS-ACTION-ITEM
    StateManagementEnterSuspendToRamOsActionItem                           = 2214,
    /// STATE-MANAGEMENT-ERROR-INTERFACE
    StateManagementErrorInterface                                          = 453,
    /// STATE-MANAGEMENT-FUNCTION-GROUP-SWITCH-NOTIFICATION-INTERFACE
    StateManagementFunctionGroupSwitchNotificationInterface                = 2426,
    /// STATE-MANAGEMENT-LEAVE-SUSPEND-TO-RAM-ACTION-ITEM
    StateManagementLeaveSuspendToRamActionItem                             = 1963,
    /// STATE-MANAGEMENT-MODULE-INSTANTIATION
    StateManagementModuleInstantiation                                     = 1829,
    /// STATE-MANAGEMENT-NM-ACTION-ITEM
    StateManagementNmActionItem                                            = 449,
    /// STATE-MANAGEMENT-NOTIFICATION-INTERFACE
    StateManagementNotificationInterface                                   = 2888,
    /// STATE-MANAGEMENT-PHM-ERROR-INTERFACE
    StateManagementPhmErrorInterface                                       = 1391,
    /// STATE-MANAGEMENT-PORT-INTERFACE
    StateManagementPortInterface                                           = 1281,
    /// STATE-MANAGEMENT-REQUEST-ERROR
    StateManagementRequestError                                            = 2076,
    /// STATE-MANAGEMENT-REQUEST-INTERFACE
    StateManagementRequestInterface                                        = 2736,
    /// STATE-MANAGEMENT-REQUEST-TRIGGER
    StateManagementRequestTrigger                                          = 1746,
    /// STATE-MANAGEMENT-SET-FUNCTION-GROUP-STATE-ACTION-ITEM
    StateManagementSetFunctionGroupStateActionItem                         = 1409,
    /// STATE-MANAGEMENT-SLEEP-ACTION-ITEM
    StateManagementSleepActionItem                                         = 247,
    /// STATE-MANAGEMENT-STATE-MACHINE-ACTION-ITEM
    StateManagementStateMachineActionItem                                  = 1811,
    /// STATE-MANAGEMENT-STATE-NOTIFICATION
    StateManagementStateNotification                                       = 1067,
    /// STATE-MANAGEMENT-STATE-REQUEST
    StateManagementStateRequest                                            = 2739,
    /// STATE-MANAGEMENT-SUSPEND-TO-RAM-ACTION-ITEM
    StateManagementSuspendToRamActionItem                                  = 2570,
    /// STATE-MANAGEMENT-SYNC-ACTION-ITEM
    StateManagementSyncActionItem                                          = 521,
    /// STATE-MANAGEMENT-TRIGGER-INTERFACE
    StateManagementTriggerInterface                                        = 1659,
    /// STATIC-OR-DYNAMIC-PART-TRIGGER
    StaticOrDynamicPartTrigger                                             = 848,
    /// STATIC-PART-TRIGGER
    StaticPartTrigger                                                      = 1315,
    /// STATIC-SOCKET-CONNECTION
    StaticSocketConnection                                                 = 1941,
    /// STATUS-BIT-AGING-AND-DISPLACEMENT
    StatusBitAgingAndDisplacement                                          = 866,
    /// STATUS-BIT-NORMAL
    StatusBitNormal                                                        = 1598,
    /// STD
    Std                                                                    = 2273,
    /// STD-AXIS
    StdAxis                                                                = 1601,
    /// STD-CPP-IMPLEMENTATION-DATA-TYPE
    StdCppImplementationDataType                                           = 2402,
    /// STD_AXIS
    Stdaxis                                                                = 591,
    /// STEADY
    Steady                                                                 = 2653,
    /// STIMULUS-SYNCHRONIZATION
    StimulusSynchronization                                                = 960,
    /// STOP
    Stop                                                                   = 1504,
    /// STOP-TRIGGER
    StopTrigger                                                            = 1919,
    /// STORE-EVENT
    StoreEvent                                                             = 968,
    /// STORE-PERSISTENTLY
    StorePersistently                                                      = 1465,
    /// STRICT-MODE
    StrictMode                                                             = 1904,
    /// STRICT-MONOTONOUS
    StrictMonotonous                                                       = 2908,
    /// STRICT-PRIORITY
    StrictPriority                                                         = 1765,
    /// STRICTLY-DECREASING
    StrictlyDecreasing                                                     = 919,
    /// STRICTLY-INCREASING
    StrictlyIncreasing                                                     = 2170,
    /// STRING
    String                                                                 = 1199,
    /// STRUCTURED-REQ
    StructuredReq                                                          = 2946,
    /// SU
    Su                                                                     = 516,
    /// SUPERVISED-ENTITY-CHECKPOINT-NEEDS
    SupervisedEntityCheckpointNeeds                                        = 2790,
    /// SUPERVISED-ENTITY-NEEDS
    SupervisedEntityNeeds                                                  = 403,
    /// SUPERVISION-CHECKPOINT
    SupervisionCheckpoint                                                  = 420,
    /// SUPERVISION-ENTITY
    SupervisionEntity                                                      = 125,
    /// SUPERVISION-MODE
    SupervisionMode                                                        = 1458,
    /// SUPERVISION-MODE-CONDITION
    SupervisionModeCondition                                               = 2405,
    /// SUPPLIER
    Supplier                                                               = 661,
    /// SUPPORTS-BUFFER-LOCKING
    SupportsBufferLocking                                                  = 2147,
    /// SUSPEND-TO-RAM-AWARE
    SuspendToRamAware                                                      = 77,
    /// SUSPEND-TO-RAM-HUB-INTERFACE
    SuspendToRamHubInterface                                               = 2183,
    /// SUSPEND-TO-RAM-HUB-MAPPING
    SuspendToRamHubMapping                                                 = 172,
    /// SUSPEND-TO-RAM-MODULE-INSTANTIATION
    SuspendToRamModuleInstantiation                                        = 954,
    /// SUSPEND-TO-RAM-NOT-SUPPORTED
    SuspendToRamNotSupported                                               = 1612,
    /// SUSPEND-TO-RAM-SATELLITE-INTERFACE
    SuspendToRamSatelliteInterface                                         = 471,
    /// SUSPEND-TO-RAM-SATELLITE-MAPPING
    SuspendToRamSatelliteMapping                                           = 63,
    /// SUSPEND-TO-RAM-TOLERANT
    SuspendToRamTolerant                                                   = 913,
    /// SV
    Sv                                                                     = 750,
    /// SVG
    Svg                                                                    = 1577,
    /// SW
    Sw                                                                     = 2573,
    /// SW-ADDR-METHOD
    SwAddrMethod                                                           = 1759,
    /// SW-AXIS-TYPE
    SwAxisType                                                             = 1832,
    /// SW-BASE-TYPE
    SwBaseType                                                             = 2341,
    /// SW-CALIBRATION-METHOD
    SwCalibrationMethod                                                    = 2870,
    /// SW-CALPRM-PROTOTYPE
    SwCalprmPrototype                                                      = 2520,
    /// SW-CLASS-ATTR-IMPL
    SwClassAttrImpl                                                        = 1770,
    /// SW-CLASS-INSTANCE
    SwClassInstance                                                        = 1727,
    /// SW-CLASS-PROTOTYPE
    SwClassPrototype                                                       = 2531,
    /// SW-CODE-SYNTAX
    SwCodeSyntax                                                           = 1845,
    /// SW-COMPONENT-MAPPING-CONSTRAINTS
    SwComponentMappingConstraints                                          = 1890,
    /// SW-COMPONENT-PROTOTYPE
    SwComponentPrototype                                                   = 2547,
    /// SW-COMPONENT-TYPE
    SwComponentType                                                        = 1435,
    /// SW-CONNECTOR
    SwConnector                                                            = 2632,
    /// SW-GENERIC-AXIS-PARAM-TYPE
    SwGenericAxisParamType                                                 = 696,
    /// SW-INSTANCE
    SwInstance                                                             = 1937,
    /// SW-MC-BASE-TYPE
    SwMcBaseType                                                           = 445,
    /// SW-MC-FRAME
    SwMcFrame                                                              = 652,
    /// SW-MC-INTERFACE
    SwMcInterface                                                          = 2441,
    /// SW-MC-INTERFACE-SOURCE
    SwMcInterfaceSource                                                    = 2883,
    /// SW-RECORD-LAYOUT
    SwRecordLayout                                                         = 2601,
    /// SW-SERVICE-ARG
    SwServiceArg                                                           = 2781,
    /// SW-SERVICE-PROTOTYPE
    SwServicePrototype                                                     = 585,
    /// SW-SYSTEMCONST
    SwSystemconst                                                          = 2706,
    /// SW-SYSTEMCONSTANT-VALUE-SET
    SwSystemconstantValueSet                                               = 419,
    /// SW-VARIABLE-PROTOTYPE
    SwVariablePrototype                                                    = 117,
    /// SWC
    Swc                                                                    = 2532,
    /// SWC-BSW-MAPPING
    SwcBswMapping                                                          = 857,
    /// SWC-IMPLEMENTATION
    SwcImplementation                                                      = 617,
    /// SWC-INTERNAL-BEHAVIOR
    SwcInternalBehavior                                                    = 2047,
    /// SWC-MODE-MANAGER-ERROR-EVENT
    SwcModeManagerErrorEvent                                               = 1723,
    /// SWC-MODE-SWITCH-EVENT
    SwcModeSwitchEvent                                                     = 1135,
    /// SWC-SERVICE-DEPENDENCY
    SwcServiceDependency                                                   = 1500,
    /// SWC-TIMING
    SwcTiming                                                              = 128,
    /// SWC-TO-APPLICATION-PARTITION-MAPPING
    SwcToApplicationPartitionMapping                                       = 2430,
    /// SWC-TO-ECU-MAPPING
    SwcToEcuMapping                                                        = 1302,
    /// SWC-TO-IMPL-MAPPING
    SwcToImplMapping                                                       = 1007,
    /// SWITCH
    Switch                                                                 = 1897,
    /// SWITCH-ASYNCHRONOUS-TRAFFIC-SHAPER-GROUP-ENTRY
    SwitchAsynchronousTrafficShaperGroupEntry                              = 2446,
    /// SWITCH-ATS-INSTANCE-ENTRY
    SwitchAtsInstanceEntry                                                 = 1888,
    /// SWITCH-FLOW-METERING-ENTRY
    SwitchFlowMeteringEntry                                                = 1682,
    /// SWITCH-STREAM-FILTER-ACTION-DEST-PORT-MODIFICATION
    SwitchStreamFilterActionDestPortModification                           = 2650,
    /// SWITCH-STREAM-FILTER-ENTRY
    SwitchStreamFilterEntry                                                = 2754,
    /// SWITCH-STREAM-FILTER-RULE
    SwitchStreamFilterRule                                                 = 2951,
    /// SWITCH-STREAM-GATE-ENTRY
    SwitchStreamGateEntry                                                  = 2467,
    /// SWITCH-STREAM-IDENTIFICATION
    SwitchStreamIdentification                                             = 352,
    /// SYMBOL-PROPS
    SymbolProps                                                            = 1656,
    /// SYMBOLIC-NAME-PROPS
    SymbolicNameProps                                                      = 129,
    /// SYMMETRIC
    Symmetric                                                              = 2534,
    /// SYMMETRIC-KEY
    SymmetricKey                                                           = 299,
    /// SYNC-BASE-TIME-MANAGER
    SyncBaseTimeManager                                                    = 1600,
    /// SYNC-TIME-BASE-MGR-USER-NEEDS
    SyncTimeBaseMgrUserNeeds                                               = 1022,
    /// SYNCHRONIZATION-POINT-CONSTRAINT
    SynchronizationPointConstraint                                         = 988,
    /// SYNCHRONIZATION-TIMING-CONSTRAINT
    SynchronizationTimingConstraint                                        = 1661,
    /// SYNCHRONIZED
    Synchronized                                                           = 1864,
    /// SYNCHRONIZED-MASTER-TIME-BASE
    SynchronizedMasterTimeBase                                             = 787,
    /// SYNCHRONIZED-SLAVE-TIME-BASE
    SynchronizedSlaveTimeBase                                              = 1697,
    /// SYNCHRONIZED-TIME-BASE-CONSUMER
    SynchronizedTimeBaseConsumer                                           = 480,
    /// SYNCHRONIZED-TIME-BASE-CONSUMER-INTERFACE
    SynchronizedTimeBaseConsumerInterface                                  = 1544,
    /// SYNCHRONIZED-TIME-BASE-PROVIDER
    SynchronizedTimeBaseProvider                                           = 757,
    /// SYNCHRONIZED-TIME-BASE-PROVIDER-INTERFACE
    SynchronizedTimeBaseProviderInterface                                  = 2365,
    /// SYNCHRONOUS
    Synchronous                                                            = 2255,
    /// SYNCHRONOUS-SERVER-CALL-POINT
    SynchronousServerCallPoint                                             = 805,
    /// SYSTEM
    System                                                                 = 1397,
    /// SYSTEM-COM-SPEC-DEFINITION-SET
    SystemComSpecDefinitionSet                                             = 1533,
    /// SYSTEM-DESIGN-TIME
    SystemDesignTime                                                       = 2723,
    /// SYSTEM-MAPPING
    SystemMapping                                                          = 651,
    /// SYSTEM-MEMORY-USAGE
    SystemMemoryUsage                                                      = 182,
    /// SYSTEM-SIGNAL
    SystemSignal                                                           = 1815,
    /// SYSTEM-SIGNAL-GROUP
    SystemSignalGroup                                                      = 213,
    /// SYSTEM-SIGNAL-GROUP-TO-COMMUNICATION-RESOURCE-MAPPING
    SystemSignalGroupToCommunicationResourceMapping                        = 2345,
    /// SYSTEM-SIGNAL-TO-COMMUNICATION-RESOURCE-MAPPING
    SystemSignalToCommunicationResourceMapping                             = 58,
    /// SYSTEM-SUPPLIER-BOOT
    SystemSupplierBoot                                                     = 291,
    /// SYSTEM-SUPPLIER-BOOT-RESP-APP
    SystemSupplierBootRespApp                                              = 104,
    /// SYSTEM-TIMING
    SystemTiming                                                           = 1807,
    /// TA
    Ta                                                                     = 2673,
    /// TARGET-CONTAINER
    TargetContainer                                                        = 2249,
    /// TASK
    Task                                                                   = 417,
    /// TC
    Tc                                                                     = 1797,
    /// TCP
    Tcp                                                                    = 897,
    /// TCP-OPTION-FILTER-LIST
    TcpOptionFilterList                                                    = 567,
    /// TCP-OPTION-FILTER-SET
    TcpOptionFilterSet                                                     = 774,
    /// TD-CP-SOFTWARE-CLUSTER-MAPPING
    TdCpSoftwareClusterMapping                                             = 1101,
    /// TD-CP-SOFTWARE-CLUSTER-MAPPING-SET
    TdCpSoftwareClusterMappingSet                                          = 2069,
    /// TD-CP-SOFTWARE-CLUSTER-RESOURCE-MAPPING
    TdCpSoftwareClusterResourceMapping                                     = 1737,
    /// TD-EVENT-BSW
    TdEventBsw                                                             = 2564,
    /// TD-EVENT-BSW-INTERNAL-BEHAVIOR
    TdEventBswInternalBehavior                                             = 1285,
    /// TD-EVENT-BSW-MODE-DECLARATION
    TdEventBswModeDeclaration                                              = 407,
    /// TD-EVENT-BSW-MODULE
    TdEventBswModule                                                       = 2885,
    /// TD-EVENT-COM
    TdEventCom                                                             = 1144,
    /// TD-EVENT-COMPLEX
    TdEventComplex                                                         = 382,
    /// TD-EVENT-CYCLE-START
    TdEventCycleStart                                                      = 1210,
    /// TD-EVENT-FR-CLUSTER-CYCLE-START
    TdEventFrClusterCycleStart                                             = 855,
    /// TD-EVENT-FRAME
    TdEventFrame                                                           = 1017,
    /// TD-EVENT-FRAME-ETHERNET
    TdEventFrameEthernet                                                   = 1528,
    /// TD-EVENT-I-PDU
    TdEventIPdu                                                            = 1368,
    /// TD-EVENT-I-SIGNAL
    TdEventISignal                                                         = 881,
    /// TD-EVENT-MODE-DECLARATION
    TdEventModeDeclaration                                                 = 2325,
    /// TD-EVENT-OPERATION
    TdEventOperation                                                       = 2586,
    /// TD-EVENT-SERVICE-INSTANCE
    TdEventServiceInstance                                                 = 1585,
    /// TD-EVENT-SERVICE-INSTANCE-DISCOVERY
    TdEventServiceInstanceDiscovery                                        = 32,
    /// TD-EVENT-SERVICE-INSTANCE-EVENT
    TdEventServiceInstanceEvent                                            = 739,
    /// TD-EVENT-SERVICE-INSTANCE-FIELD
    TdEventServiceInstanceField                                            = 2095,
    /// TD-EVENT-SERVICE-INSTANCE-METHOD
    TdEventServiceInstanceMethod                                           = 249,
    /// TD-EVENT-SLLET
    TdEventSllet                                                           = 2700,
    /// TD-EVENT-SLLET-PORT
    TdEventSlletPort                                                       = 1142,
    /// TD-EVENT-SWC
    TdEventSwc                                                             = 2811,
    /// TD-EVENT-SWC-INTERNAL-BEHAVIOR
    TdEventSwcInternalBehavior                                             = 2189,
    /// TD-EVENT-SWC-INTERNAL-BEHAVIOR-REFERENCE
    TdEventSwcInternalBehaviorReference                                    = 2432,
    /// TD-EVENT-TRIGGER
    TdEventTrigger                                                         = 760,
    /// TD-EVENT-TT-CAN-CYCLE-START
    TdEventTtCanCycleStart                                                 = 956,
    /// TD-EVENT-VARIABLE-DATA-PROTOTYPE
    TdEventVariableDataPrototype                                           = 909,
    /// TD-EVENT-VFB
    TdEventVfb                                                             = 2310,
    /// TD-EVENT-VFB-PORT
    TdEventVfbPort                                                         = 2333,
    /// TD-EVENT-VFB-PORT-GROUP
    TdEventVfbPortGroup                                                    = 1095,
    /// TD-EVENT-VFB-REFERENCE
    TdEventVfbReference                                                    = 367,
    /// TDLET-ZONE-CLOCK
    TdletZoneClock                                                         = 2928,
    /// TE
    Te                                                                     = 2484,
    /// TERMINATE
    Terminate                                                              = 171,
    /// TEST-FAILED
    TestFailed                                                             = 2362,
    /// TEST-FAILED-BIT
    TestFailedBit                                                          = 1881,
    /// TEST-FAILED-THIS-OPERATION-CYCLE
    TestFailedThisOperationCycle                                           = 1187,
    /// TEST-PASSED
    TestPassed                                                             = 2676,
    /// TESTED
    Tested                                                                 = 1609,
    /// TESTED-AND-FAILED
    TestedAndFailed                                                        = 837,
    /// TG
    Tg                                                                     = 131,
    /// TH
    Th                                                                     = 1837,
    /// TI
    Ti                                                                     = 292,
    /// TIFF
    Tiff                                                                   = 2540,
    /// TIME
    Time                                                                   = 608,
    /// TIME-BASE-PROVIDER-TO-PERSISTENCY-MAPPING
    TimeBaseProviderToPersistencyMapping                                   = 2390,
    /// TIME-BASE-RESOURCE
    TimeBaseResource                                                       = 1234,
    /// TIME-MASTER
    TimeMaster                                                             = 2191,
    /// TIME-SERVICE
    TimeService                                                            = 426,
    /// TIME-SLAVE
    TimeSlave                                                              = 1503,
    /// TIME-SYNC-MODULE-INSTANTIATION
    TimeSyncModuleInstantiation                                            = 751,
    /// TIME-SYNC-PORT-PROTOTYPE-TO-TIME-BASE-MAPPING
    TimeSyncPortPrototypeToTimeBaseMapping                                 = 105,
    /// TIME-SYNC-SERVER-CONFIGURATION
    TimeSyncServerConfiguration                                            = 1821,
    /// TIME-SYNCHRONIZATION-INTERFACE
    TimeSynchronizationInterface                                           = 243,
    /// TIME-SYNCHRONIZATION-MASTER-INTERFACE
    TimeSynchronizationMasterInterface                                     = 1536,
    /// TIME-SYNCHRONIZATION-PURE-LOCAL-INTERFACE
    TimeSynchronizationPureLocalInterface                                  = 1403,
    /// TIME-SYNCHRONIZATION-SLAVE-INTERFACE
    TimeSynchronizationSlaveInterface                                      = 194,
    /// TIMEOUT
    Timeout                                                                = 991,
    /// TIMING-CLOCK
    TimingClock                                                            = 2196,
    /// TIMING-CLOCK-SYNC-ACCURACY
    TimingClockSyncAccuracy                                                = 2858,
    /// TIMING-CONDITION
    TimingCondition                                                        = 707,
    /// TIMING-CONSTRAINT
    TimingConstraint                                                       = 1537,
    /// TIMING-DESCRIPTION
    TimingDescription                                                      = 1640,
    /// TIMING-DESCRIPTION-EVENT
    TimingDescriptionEvent                                                 = 1546,
    /// TIMING-DESCRIPTION-EVENT-CHAIN
    TimingDescriptionEventChain                                            = 41,
    /// TIMING-EVENT
    TimingEvent                                                            = 34,
    /// TIMING-EXTENSION
    TimingExtension                                                        = 1310,
    /// TIMING-EXTENSION-RESOURCE
    TimingExtensionResource                                                = 2489,
    /// TIMING-MODE-INSTANCE
    TimingModeInstance                                                     = 259,
    /// TIP
    Tip                                                                    = 534,
    /// TK
    Tk                                                                     = 863,
    /// TL
    Tl                                                                     = 2626,
    /// TLS-12
    Tls12                                                                  = 2579,
    /// TLS-13
    Tls13                                                                  = 799,
    /// TLS-CONNECTION-GROUP
    TlsConnectionGroup                                                     = 427,
    /// TLS-CRYPTO-CIPHER-SUITE
    TlsCryptoCipherSuite                                                   = 208,
    /// TLS-CRYPTO-CIPHER-SUITE-PROPS
    TlsCryptoCipherSuiteProps                                              = 2097,
    /// TLS-CRYPTO-SERVICE-MAPPING
    TlsCryptoServiceMapping                                                = 1475,
    /// TLS-DEPLOYMENT
    TlsDeployment                                                          = 601,
    /// TLS-IAM-REMOTE-SUBJECT
    TlsIamRemoteSubject                                                    = 23,
    /// TLS-JOB-MAPPING
    TlsJobMapping                                                          = 2464,
    /// TLS-JOB-REQUIREMENT
    TlsJobRequirement                                                      = 1884,
    /// TLS-SECURE-COM-PROPS
    TlsSecureComProps                                                      = 1695,
    /// TLV-DATA-ID-DEFINITION-SET
    TlvDataIdDefinitionSet                                                 = 714,
    /// TN
    Tn                                                                     = 271,
    /// TO
    To                                                                     = 2065,
    /// TOP
    Top                                                                    = 966,
    /// TOPBOT
    Topbot                                                                 = 1047,
    /// TOPIC
    Topic                                                                  = 59,
    /// TOPIC-1
    Topic1                                                                 = 1241,
    /// TOPIC-PREFIX
    TopicPrefix                                                            = 2328,
    /// TP-ADDRESS
    TpAddress                                                              = 1402,
    /// TP-CONFIG
    TpConfig                                                               = 1590,
    /// TP-CONNECTION-IDENT
    TpConnectionIdent                                                      = 390,
    /// TR
    Tr                                                                     = 1154,
    /// TRACE
    Trace                                                                  = 1025,
    /// TRACE-REFERRABLE
    TraceReferrable                                                        = 1938,
    /// TRACE-SWITCH-ARTI
    TraceSwitchArti                                                        = 1623,
    /// TRACE-SWITCH-ARTI-AND-LOG
    TraceSwitchArtiAndLog                                                  = 2205,
    /// TRACE-SWITCH-CONFIG
    TraceSwitchConfig                                                      = 332,
    /// TRACE-SWITCH-LOG
    TraceSwitchLog                                                         = 1284,
    /// TRACE-SWITCH-NONE
    TraceSwitchNone                                                        = 1833,
    /// TRACEABLE
    Traceable                                                              = 2597,
    /// TRACEABLE-TABLE
    TraceableTable                                                         = 2415,
    /// TRACEABLE-TEXT
    TraceableText                                                          = 1044,
    /// TRACED-FAILURE
    TracedFailure                                                          = 1553,
    /// TRANSFER
    Transfer                                                               = 1902,
    /// TRANSFORMATION-I-SIGNAL-PROPS-IDENT
    TransformationISignalPropsIdent                                        = 2018,
    /// TRANSFORMATION-PROPS
    TransformationProps                                                    = 1091,
    /// TRANSFORMATION-PROPS-SET
    TransformationPropsSet                                                 = 2636,
    /// TRANSFORMATION-PROPS-TO-SERVICE-INTERFACE-ELEMENT-MAPPING
    TransformationPropsToServiceInterfaceElementMapping                    = 359,
    /// TRANSFORMATION-PROPS-TO-SERVICE-INTERFACE-ELEMENT-MAPPING-SET
    TransformationPropsToServiceInterfaceElementMappingSet                 = 472,
    /// TRANSFORMATION-PROPS-TO-SERVICE-INTERFACE-MAPPING-SET
    TransformationPropsToServiceInterfaceMappingSet                        = 2481,
    /// TRANSFORMATION-TECHNOLOGY
    TransformationTechnology                                               = 2429,
    /// TRANSFORMER-ERROR-HANDLING
    TransformerErrorHandling                                               = 2389,
    /// TRANSFORMER-HARD-ERROR-EVENT
    TransformerHardErrorEvent                                              = 2167,
    /// TRANSFORMER-STATUS-FORWARDING
    TransformerStatusForwarding                                            = 2369,
    /// TRANSFORMING-I-SIGNAL
    TransformingISignal                                                    = 1444,
    /// TRANSIENT
    Transient                                                              = 2699,
    /// TRANSIENT-FAULT
    TransientFault                                                         = 1915,
    /// TRANSIENT-LOCAL
    TransientLocal                                                         = 1901,
    /// TRANSLATION-START
    TranslationStart                                                       = 375,
    /// TRANSPORT
    Transport                                                              = 1914,
    /// TRANSPORT-LAYER-INDEPENDENT-ID-COLLECTION-SET
    TransportLayerIndependentIdCollectionSet                               = 1270,
    /// TRANSPORT-LAYER-INDEPENDENT-INSTANCE-ID
    TransportLayerIndependentInstanceId                                    = 1407,
    /// TRAP
    Trap                                                                   = 522,
    /// TRIGGER
    Trigger                                                                = 456,
    /// TRIGGER-ACTIVATED
    TriggerActivated                                                       = 2949,
    /// TRIGGER-INTERFACE
    TriggerInterface                                                       = 906,
    /// TRIGGER-INTERFACE-MAPPING
    TriggerInterfaceMapping                                                = 1782,
    /// TRIGGER-RELEASED
    TriggerReleased                                                        = 369,
    /// TRIGGER-UNICAST
    TriggerUnicast                                                         = 2940,
    /// TRIGGERED
    Triggered                                                              = 2019,
    /// TRIGGERED-ON-CHANGE
    TriggeredOnChange                                                      = 572,
    /// TRIGGERED-ON-CHANGE-WITHOUT-REPETITION
    TriggeredOnChangeWithoutRepetition                                     = 1747,
    /// TRIGGERED-ON-EVALUATION
    TriggeredOnEvaluation                                                  = 2434,
    /// TRIGGERED-WITHOUT-REPETITION
    TriggeredWithoutRepetition                                             = 255,
    /// TRUE
    True                                                                   = 942,
    /// TS
    Ts                                                                     = 2913,
    /// TT
    Tt                                                                     = 1718,
    /// TTCAN-CLUSTER
    TtcanCluster                                                           = 2222,
    /// TTCAN-COMMUNICATION-CONNECTOR
    TtcanCommunicationConnector                                            = 2868,
    /// TTCAN-COMMUNICATION-CONTROLLER
    TtcanCommunicationController                                           = 2009,
    /// TTCAN-PHYSICAL-CHANNEL
    TtcanPhysicalChannel                                                   = 616,
    /// TUNNEL
    Tunnel                                                                 = 381,
    /// TW
    Tw                                                                     = 2689,
    /// TX-REF-TRIGGER
    TxRefTrigger                                                           = 19,
    /// TX-REF-TRIGGER-GAP
    TxRefTriggerGap                                                        = 1216,
    /// TX-TRIGGER-MERGED
    TxTriggerMerged                                                        = 858,
    /// TX-TRIGGER-SINGLE
    TxTriggerSingle                                                        = 2461,
    /// UCM
    Ucm                                                                    = 323,
    /// UCM-DESCRIPTION
    UcmDescription                                                         = 430,
    /// UCM-MASTER
    UcmMaster                                                              = 122,
    /// UCM-MASTER-MODULE-INSTANTIATION
    UcmMasterModuleInstantiation                                           = 523,
    /// UCM-MODULE-INSTANTIATION
    UcmModuleInstantiation                                                 = 148,
    /// UCM-RETRY-STRATEGY
    UcmRetryStrategy                                                       = 387,
    /// UCM-STEP
    UcmStep                                                                = 613,
    /// UCM-SUBORDINATE-MODULE-INSTANTIATION
    UcmSubordinateModuleInstantiation                                      = 634,
    /// UCM-TO-TIME-BASE-RESOURCE-MAPPING
    UcmToTimeBaseResourceMapping                                           = 2618,
    /// UDP
    Udp                                                                    = 990,
    /// UDP-CHECKSUM-DISABLED
    UdpChecksumDisabled                                                    = 2847,
    /// UDP-CHECKSUM-ENABLED
    UdpChecksumEnabled                                                     = 415,
    /// UDP-NM
    UdpNm                                                                  = 2591,
    /// UDP-NM-CLUSTER
    UdpNmCluster                                                           = 246,
    /// UDP-NM-NODE
    UdpNmNode                                                              = 2840,
    /// UDS
    Uds                                                                    = 1125,
    /// UK
    Uk                                                                     = 2052,
    /// UNDECIDED
    Undecided                                                              = 1822,
    /// UNDEFINED
    Undefined                                                              = 1195,
    /// UNIT
    Unit                                                                   = 1388,
    /// UNIT-GROUP
    UnitGroup                                                              = 1716,
    /// UNNUMBER
    Unnumber                                                               = 1655,
    /// UNSPECIFIED
    Unspecified                                                            = 631,
    /// UP-LINK-PORT
    UpLinkPort                                                             = 2148,
    /// UPDATE
    Update                                                                 = 1082,
    /// UPDATE-CONFIGURATION
    UpdateConfiguration                                                    = 2247,
    /// UPLOADABLE-DEPLOYMENT-ELEMENT
    UploadableDeploymentElement                                            = 2684,
    /// UPLOADABLE-DESIGN-ELEMENT
    UploadableDesignElement                                                = 2295,
    /// UPLOADABLE-EXCLUSIVE-PACKAGE-ELEMENT
    UploadableExclusivePackageElement                                      = 1278,
    /// UPLOADABLE-PACKAGE-ELEMENT
    UploadablePackageElement                                               = 2950,
    /// UR
    Ur                                                                     = 2896,
    /// URI-DESCRIPTION
    UriDescription                                                         = 2769,
    /// USE-ARGUMENT-TYPE
    UseArgumentType                                                        = 2158,
    /// USE-ARRAY-BASE-TYPE
    UseArrayBaseType                                                       = 1418,
    /// USE-FIRST-CONTEXT-DATA
    UseFirstContextData                                                    = 684,
    /// USE-LAST-CONTEXT-DATA
    UseLastContextData                                                     = 1541,
    /// USE-VOID
    UseVoid                                                                = 1176,
    /// USER
    User                                                                   = 825,
    /// USER-DEFINED
    UserDefined                                                            = 1353,
    /// USER-DEFINED-CLUSTER
    UserDefinedCluster                                                     = 1425,
    /// USER-DEFINED-COMMUNICATION-CONNECTOR
    UserDefinedCommunicationConnector                                      = 159,
    /// USER-DEFINED-COMMUNICATION-CONTROLLER
    UserDefinedCommunicationController                                     = 2654,
    /// USER-DEFINED-ETHERNET-FRAME
    UserDefinedEthernetFrame                                               = 1267,
    /// USER-DEFINED-EVENT-DEPLOYMENT
    UserDefinedEventDeployment                                             = 2071,
    /// USER-DEFINED-FIELD-DEPLOYMENT
    UserDefinedFieldDeployment                                             = 870,
    /// USER-DEFINED-GLOBAL-TIME-MASTER
    UserDefinedGlobalTimeMaster                                            = 2694,
    /// USER-DEFINED-GLOBAL-TIME-SLAVE
    UserDefinedGlobalTimeSlave                                             = 2284,
    /// USER-DEFINED-I-PDU
    UserDefinedIPdu                                                        = 2296,
    /// USER-DEFINED-METHOD-DEPLOYMENT
    UserDefinedMethodDeployment                                            = 2572,
    /// USER-DEFINED-PDU
    UserDefinedPdu                                                         = 238,
    /// USER-DEFINED-PHYSICAL-CHANNEL
    UserDefinedPhysicalChannel                                             = 2910,
    /// USER-DEFINED-SERVICE-INSTANCE-TO-MACHINE-MAPPING
    UserDefinedServiceInstanceToMachineMapping                             = 363,
    /// USER-DEFINED-SERVICE-INTERFACE-DEPLOYMENT
    UserDefinedServiceInterfaceDeployment                                  = 2374,
    /// USER-DEFINED-TRANSFORMATION-PROPS
    UserDefinedTransformationProps                                         = 1674,
    /// USES-LOGGING
    UsesLogging                                                            = 2740,
    /// UZ
    Uz                                                                     = 1282,
    /// V-2-X-ACTIVE-SUPPORTED
    V2XActiveSupported                                                     = 532,
    /// V-2-X-DATA-MANAGER-NEEDS
    V2XDataManagerNeeds                                                    = 536,
    /// V-2-X-FAC-USER-NEEDS
    V2XFacUserNeeds                                                        = 694,
    /// V-2-X-FACILITIES
    V2XFacilities                                                          = 1953,
    /// V-2-X-M-USER-NEEDS
    V2XMUserNeeds                                                          = 1473,
    /// V-2-X-MANAGEMENT
    V2XManagement                                                          = 2059,
    /// V-2-X-NOT-SUPPORTED
    V2XNotSupported                                                        = 1895,
    /// VALID
    Valid                                                                  = 337,
    /// VAR
    Var                                                                    = 186,
    /// VAR-FAST
    VarFast                                                                = 424,
    /// VAR-NO-INIT
    VarNoInit                                                              = 358,
    /// VAR-POWER-ON-INIT
    VarPowerOnInit                                                         = 180,
    /// VARIABLE-ACCESS
    VariableAccess                                                         = 40,
    /// VARIABLE-AND-PARAMETER-INTERFACE-MAPPING
    VariableAndParameterInterfaceMapping                                   = 2216,
    /// VARIABLE-DATA-PROTOTYPE
    VariableDataPrototype                                                  = 2577,
    /// VARIABLE-DATA-PROTOTYPE-RECEIVED
    VariableDataPrototypeReceived                                          = 1643,
    /// VARIABLE-DATA-PROTOTYPE-SENT
    VariableDataPrototypeSent                                              = 1242,
    /// VARIABLE-SIZE
    VariableSize                                                           = 992,
    /// VARIANT-LINK-TIME
    VariantLinkTime                                                        = 650,
    /// VARIANT-POST-BUILD
    VariantPostBuild                                                       = 871,
    /// VARIANT-POST-BUILD-LOADABLE
    VariantPostBuildLoadable                                               = 2396,
    /// VARIANT-POST-BUILD-SELECTABLE
    VariantPostBuildSelectable                                             = 2468,
    /// VARIANT-PRE-COMPILE
    VariantPreCompile                                                      = 2126,
    /// VARIATION-POINT-PROXY
    VariationPointProxy                                                    = 2580,
    /// VEHICLE-PACKAGE
    VehiclePackage                                                         = 2091,
    /// VEHICLE-ROLLOUT-STEP
    VehicleRolloutStep                                                     = 683,
    /// VENDOR
    Vendor                                                                 = 2813,
    /// VENDOR-SPECIFIC
    VendorSpecific                                                         = 1336,
    /// VENDOR-SPECIFIC-SERVICE-NEEDS
    VendorSpecificServiceNeeds                                             = 1107,
    /// VERBOSE
    Verbose                                                                = 762,
    /// VERIFICATION
    Verification                                                           = 1231,
    /// VERIFY
    Verify                                                                 = 2125,
    /// VERSION-1
    Version1                                                               = 1628,
    /// VERTEX-OF-TARGET-CONTAINER
    VertexOfTargetContainer                                                = 2749,
    /// VFB-TIMING
    VfbTiming                                                              = 2820,
    /// VI
    Vi                                                                     = 1373,
    /// VIDEO-FRAME
    VideoFrame                                                             = 2301,
    /// VIDEO-LINE
    VideoLine                                                              = 2338,
    /// VIEW-MAP
    ViewMap                                                                = 2607,
    /// VIEW-MAP-SET
    ViewMapSet                                                             = 446,
    /// VLAN-CONFIG
    VlanConfig                                                             = 835,
    /// VO
    Vo                                                                     = 1688,
    /// VOLATILE
    Volatile                                                               = 791,
    /// WAIT-FOR-VEHICLE-SAFE-STATE
    WaitForVehicleSafeState                                                = 2156,
    /// WAIT-POINT
    WaitPoint                                                              = 797,
    /// WAIT-TIME-DATE
    WaitTimeDate                                                           = 2304,
    /// WARMUP
    Warmup                                                                 = 1626,
    /// WARN
    Warn                                                                   = 2604,
    /// WARNING
    Warning                                                                = 1571,
    /// WARNING-INDICATOR-REQUESTED-BIT-NEEDS
    WarningIndicatorRequestedBitNeeds                                      = 1795,
    /// WATCH-DOG-MANAGER
    WatchDogManager                                                        = 2695,
    /// WATCH-TRIGGER
    WatchTrigger                                                           = 1384,
    /// WATCH-TRIGGER-GAP
    WatchTriggerGap                                                        = 1345,
    /// WATCHDOG-ACTION-ITEM
    WatchdogActionItem                                                     = 2882,
    /// WATCHDOG-PHM-ACTION-ITEM
    WatchdogPhmActionItem                                                  = 565,
    /// WEIGHTED-ROUND-ROBIN
    WeightedRoundRobin                                                     = 2693,
    /// WILL-CALL
    WillCall                                                               = 119,
    /// WILL-RECEIVE
    WillReceive                                                            = 1957,
    /// WILL-SEND
    WillSend                                                               = 1969,
    /// WO
    Wo                                                                     = 1066,
    /// WONT-CALL
    WontCall                                                               = 2952,
    /// WONT-RECEIVE
    WontReceive                                                            = 721,
    /// WONT-SEND
    WontSend                                                               = 2797,
    /// WORST-CASE-HEAP-USAGE
    WorstCaseHeapUsage                                                     = 566,
    /// WORST-CASE-STACK-USAGE
    WorstCaseStackUsage                                                    = 230,
    /// WRITE
    Write                                                                  = 330,
    /// WRITE-ONLY
    WriteOnly                                                              = 1077,
    /// WRITE-ONLY-ONCE
    WriteOnlyOnce                                                          = 1208,
    /// WRONG-TRIGGER
    WrongTrigger                                                           = 633,
    /// X-509
    X509                                                                   = 1343,
    /// X-MII
    XMii                                                                   = 1123,
    /// X-MMI
    XMmi                                                                   = 1038,
    /// XCP
    Xcp                                                                    = 1972,
    /// XCP-PDU
    XcpPdu                                                                 = 1109,
    /// XDOC
    Xdoc                                                                   = 1207,
    /// XFILE
    Xfile                                                                  = 1570,
    /// XG-MII
    XgMii                                                                  = 898,
    /// XH
    Xh                                                                     = 609,
    /// XOR
    Xor                                                                    = 2875,
    /// XREF-TARGET
    XrefTarget                                                             = 719,
    /// XXG-MII
    XxgMii                                                                 = 1446,
    /// XYZ
    Xyz                                                                    = 2364,
    /// YCBCR
    Ycbcr                                                                  = 65,
    /// YCGCO
    Ycgco                                                                  = 2941,
    /// YCM
    Ycm                                                                    = 1045,
    /// YO
    Yo                                                                     = 2194,
    /// ZH
    Zh                                                                     = 2281,
    /// ZU
    Zu                                                                     = 2642,
    /// default
    default                                                                = 1001,
    /// preserve
    preserve                                                               = 2641,
}

#[rustfmt::skip]
static STRING_DATA: &str = concat!(
    "DIAGNOSTIC-SOVD-GROUP",
    "PERSISTENCY-DEPLOYMENT-TO-DLT-LOG-SINK-MAPPING",
    "NO-SHOW-SHORT-NAME",
    "FLAT-INSTANCE-DESCRIPTOR",
    "CPP-IMPLEMENTATION-DATA-TYPE",
    "BSW-INTERRUPT-EVENT",
    "PROPRIETARY-1",
    "CALCULATED",
    "4-2-0",
    "ON-CHANGE",
    "AUTHENTICATE",
    "SAFETY",
    "RUNTIME-ERROR",
    "APMC-ABSTRACT-RESTRICTED-STRING-PARAM-DEF",
    "FIREWALL-RULE",
    "DIAGNOSTIC-CUSTOM-SERVICE-INSTANCE",
    "LIGHT",
    "RUN-CONTINUOUS",
    "DIAGNOSTIC-OPERATION-CYCLE-NEEDS",
    "TX-REF-TRIGGER",
    "PARAMETER-DATA-PROTOTYPE",
    "REBOOT",
    "DETERMINISTIC-CLIENT",
    "TLS-IAM-REMOTE-SUBJECT",
    "NOT-EQUAL",
    "ADAPTIVE-SERVICE-STOP-SUBSCRIPTION-COMPLETED",
    "SCHEDULE-VARIANT-3",
    "SOMEIP-REQUIRED-EVENT-GROUP",
    "DIAGNOSTIC-DO-IP-TRIGGER-VEHICLE-ANNOUNCEMENT-PORT-MAPPING",
    "SM",
    "NET",
    "FM-ATTRIBUTE-DEF",
    "TD-EVENT-SERVICE-INSTANCE-DISCOVERY",
    "EXTENDED",
    "TIMING-EVENT",
    "COUPLING-ELEMENT",
    "ECUC-CHOICE-REFERENCE-DEF",
    "CONNECT",
    "CONCRETE-CLASS-TAILORING",
    "IP-SEC-CONFIG-PROPS",
    "VARIABLE-ACCESS",
    "TIMING-DESCRIPTION-EVENT-CHAIN",
    "SERVICE-NEEDS",
    "IDSM-TIMESTAMP-PROVIDER-MAPPING",
    "FRAME-TRIGGERING",
    "DIAGNOSTIC-INDICATOR-PORT-MAPPING",
    "COM-EVENT-GRANT-DESIGN",
    "PHM-HEALTH-CHANNEL-STATUS",
    "FORWARD-AS-IS",
    "DIAGNOSTIC-REQUEST-EMISSION-RELATED-DTC-CLASS",
    "AS-IS",
    "RAW-DATA-STREAM-CLIENT-INTERFACE",
    "DATA-EXCHANGE-POINT",
    "DDS-PROVIDED-SERVICE-INSTANCE",
    "ADAPTIVE-EVENT-RECEIVED",
    "CURVE_AXIS",
    "CONFIRMED",
    "MESSAGE-TO-BYPASS-CAN-SEC-COMMUNICATION-MAPPING",
    "SYSTEM-SIGNAL-TO-COMMUNICATION-RESOURCE-MAPPING",
    "TOPIC",
    "DIAGNOSTIC-DO-IP-CUSTOM-PAYLOAD-ABSTRACT-PORT-MAPPING",
    "DIAGNOSTIC-CLEAR-CONDITION-GROUP",
    "APPLICATION-ENDPOINT",
    "SUSPEND-TO-RAM-SATELLITE-MAPPING",
    "DIAGNOSTIC-ROUTINE-CONTROL-CLASS",
    "YCBCR",
    "PASSIVE",
    "COMMUNICATION-CLUSTER",
    "DIAGNOSTIC-READ-DTC-INFORMATION",
    "CAN-PHYSICAL-CHANNEL",
    "BR",
    "ALL-INDICES-SAME-ARRAY-SIZE",
    "DEFAULT-ERROR-TRACER",
    "CODE",
    "PERSISTENCY-PORT-PROTOTYPE-TO-KEY-VALUE-STORAGE-MAPPING",
    "DIAGNOSTIC-MEASUREMENT-IDENTIFIER",
    "SECURED-PDU-HEADER-32-BIT",
    "SUSPEND-TO-RAM-AWARE",
    "LOGICAL-EXPRESSION",
    "ETHERNET-CLUSTER",
    "NO-OBD-SUPPORT",
    "IS-FAILED",
    "SEARCH-FOR-ALL-INSTANCES",
    "DIAGNOSTIC-SOVD-UPDATE",
    "ASSEMBLY-SW-CONNECTOR",
    "APPLIED-STANDARD",
    "POST-BUILD",
    "COM-FIND-SERVICE-GRANT",
    "JW",
    "IDSM-QUALIFIED-EVENT-RECEIVER-INTERFACE",
    "DIAGNOSTIC-DATA-TRANSFER",
    "DIAGNOSTIC-MULTIPLE-RESOURCE-PORT-MAPPING",
    "NO-BREAK",
    "SI",
    "-500-MILES",
    "PORT-GROUP",
    "CLEAR-ALL-DTCS",
    "ISO-9141",
    "BUILD-TYPE-RELEASE",
    "EXECUTION-TIME-CONSTRAINT",
    "PROCESS",
    "NM-HANDLE-INACTIVE-TO-FUNCTION-GROUP-STATE",
    "PRE--R-4--2",
    "SENT-UNTAGGED",
    "SYSTEM-SUPPLIER-BOOT-RESP-APP",
    "TIME-SYNC-PORT-PROTOTYPE-TO-TIME-BASE-MAPPING",
    "DIAGNOSTIC-DATA-PORT-MAPPING",
    "EMISSION-RELATED-DTC",
    "COLOR-BLIND",
    "APMC-FUNCTIONAL-CLUSTER-VALUE",
    "COMMUNICATION-INTRA-PARTITION",
    "GRANT-DESIGN",
    "ORDINARY-EOC",
    "REQUIRED-AP-SERVICE-INSTANCE",
    "J-19391",
    "ADAPTIVE-SERVICE-FIND-COMPLETED",
    "DIAGNOSTIC-SOVD-DATA-CATEGORY",
    "SW-VARIABLE-PROTOTYPE",
    "COM-KEY-TO-CRYPTO-KEY-SLOT-MAPPING",
    "WILL-CALL",
    "DIAGNOSTIC-FUNCTION-INHIBIT-SOURCE",
    "BSW-SCHEDULABLE-ENTITY",
    "UCM-MASTER",
    "ECU",
    "ROOT-SW-COMPONENT-PROTOTYPE",
    "SUPERVISION-ENTITY",
    "NEW-IS-WITHIN",
    "API",
    "SWC-TIMING",
    "SYMBOLIC-NAME-PROPS",
    "DIAGNOSTIC-INPUT-OUTPUT-CONTROL-PORT-MAPPING",
    "TG",
    "NOT-ACCESSIBLE",
    "CMDT",
    "PNG",
    "BA",
    "HW-DESCRIPTION-ENTITY",
    "REQUEST-NO-RETURN",
    "SERVICE-INSTANCE-TO-APPLICATION-ENDPOINT-MAPPING",
    "AP-APPLICATION-ERROR-DOMAIN",
    "INTERFACE-MAPPING-SET",
    "INDIVIDUAL",
    "ECUC-DEFINITION-COLLECTION",
    "MAX",
    "DIAGNOSTIC-FUNCTION-IDENTIFIER",
    "DIAGNOSTIC-REQUEST-EMISSION-RELATED-DTC",
    "DYNAMIC-PART-TRIGGER",
    "END-TO-END-PROTECTION-I-SIGNAL-I-PDU",
    "UCM-MODULE-INSTANTIATION",
    "CAN-FRAME-TRIGGERING",
    "ECU-TIMING",
    "FUNCTION-GROUP-STATE-TO-NM-HANDLE",
    "DEFINE-BY-MEMORY-ADDRESS",
    "IS-OK",
    "MINIMUM-MINOR-VERSION",
    "CONFIDENTIALITY-OFFSET--50",
    "DO-IP-POWER-MODE-STATUS-NEEDS",
    "AGREED",
    "IS-LESS-THAN",
    "USER-DEFINED-COMMUNICATION-CONNECTOR",
    "CAN",
    "CALPRM",
    "DETERMINISTIC-CLIENT-RESOURCE-NEEDS",
    "EXECUTABLE-ENTITY",
    "REST-RESOURCE-DEF",
    "DLT-MESSAGE-COLLECTION-SET",
    "AB",
    "PERIODIC-RATE-MEDIUM",
    "FO",
    "DESELECTED",
    "MACHINE-TIMING",
    "TERMINATE",
    "SUSPEND-TO-RAM-HUB-MAPPING",
    "ETHERNET-COMMUNICATION-CONNECTOR",
    "FM-FEATURE-MAP-CONDITION",
    "PHM-ARBITRATION",
    "ETHERNET-WAKEUP-SLEEP-ON-DATALINE-CONFIG-SET",
    "25",
    "COM-TRIGGER-GRANT-DESIGN",
    "ABSTRACT-FUNCTIONAL-CLUSTER-DESIGN",
    "VAR-POWER-ON-INIT",
    "AR-ELEMENT",
    "SYSTEM-MEMORY-USAGE",
    "DIAGNOSTIC-TROUBLE-CODE-UDS-TO-CLEAR-CONDITION-GROUP-MAPPING",
    "DATA-PROTOTYPE",
    "CAN-COMMUNICATION-CONNECTOR",
    "VAR",
    "SCHEDULE-VARIANT-7",
    "CYCLIC-HANDLING-COM-DATA-TO-OS-TASK-PROXY-MAPPING",
    "DIAGNOSTIC-EVENT-NEEDS",
    "ALTERNATING-8-BIT",
    "ECUC-ABSTRACT-STRING-PARAM-DEF",
    "BLUEPRINT-MAPPING-SET",
    "GLOBAL-SUPERVISION",
    "TIME-SYNCHRONIZATION-SLAVE-INTERFACE",
    "COMPOSITION-SW-COMPONENT-TYPE",
    "DIAGNOSTIC-DE-AUTHENTICATION",
    "DIAGNOSTIC-ABSTRACT-SOVD-CONTENT-INTERFACE",
    "DIAGNOSTIC-REQUEST-VEHICLE-INFO",
    "16",
    "PLATFORM-HEALTH-MANAGEMENT-CONTRIBUTION",
    "DIAGNOSTIC-SOVD-BULK-DATA-PORT-MAPPING",
    "DIAGNOSTIC-REQUEST-CONTROL-OF-ON-BOARD-DEVICE-CLASS",
    "AUDIO-SAMPLE",
    "FURTHER-ACTION-BYTE-NEEDS",
    "E-2-E-PROFILE-COMPATIBILITY-PROPS",
    "IS",
    "PERSISTENCY-DEPLOYMENT",
    "TLS-CRYPTO-CIPHER-SUITE",
    "FJ",
    "SSDP",
    "STARTUP-CONFIG-SET",
    "BLINK-MODE",
    "SYSTEM-SIGNAL-GROUP",
    "DIAGNOSTIC-SOVD-ARRAY-CONTENT-ELEMENT",
    "SECURE-ON-BOARD-COMMUNICATION-NEEDS",
    "SIGNAL-BASED-EVENT-ELEMENT-TO-I-SIGNAL-TRIGGERING-MAPPING",
    "NO-NEWLINE",
    "APPLICATION-DATA-TYPE",
    "DIAGNOSTIC-IUMPR",
    "DIAGNOSTIC-GENERIC-UDS-PORT-MAPPING",
    "REST-ABSTRACT-NUMERICAL-PROPERTY-DEF",
    "DIAGNOSTIC-SOVD-METHOD",
    "SOMEIP-TP-CONFIG",
    "DLNA",
    "DOES-NOT-REPORT-EXECUTION-STATE",
    "SINGLE",
    "I-PDU-SENT-TO-IF",
    "CONSUMED-EVENT-GROUP",
    "ECUC-FUNCTION-NAME-DEF",
    "WORST-CASE-STACK-USAGE",
    "DIAGNOSTIC-REQUEST-FILE-TRANSFER-NEEDS",
    "FRAME-TRANSMITTED-ON-BUS",
    "CRYPTO-CERTIFICATE-KEY-SLOT-NEEDS",
    "DEVELOPMENT-ERROR",
    "J-1939-NM-CLUSTER",
    "CS",
    "MASKED-NEW-DIFFERS-X",
    "USER-DEFINED-PDU",
    "DIAGNOSTIC-SOVD-BULK-DATA-INTERFACE",
    "DIAGNOSTIC-DYNAMIC-DATA-IDENTIFIER",
    "SEARCH-FOR-SPECIFIC-INSTANCE",
    "MAC-ADDRESS-VLAN-MEMBERSHIP",
    "TIME-SYNCHRONIZATION-INTERFACE",
    "IEEE-1722-RAW-DATA-STREAM-CONSUMER-INTERFACE",
    "24-KHZ",
    "UDP-NM-CLUSTER",
    "STATE-MANAGEMENT-SLEEP-ACTION-ITEM",
    "LOWER-8-BIT",
    "TD-EVENT-SERVICE-INSTANCE-METHOD",
    "REQUIRED-SOMEIP-SERVICE-INSTANCE",
    "4-4-4",
    "DLT-ECU",
    "MC-FUNCTION",
    "ACCEPT-ALL",
    "TRIGGERED-WITHOUT-REPETITION",
    "LIN-PHYSICAL-CHANNEL",
    "SPEC-ELEMENT-SCOPE",
    "COMMON",
    "TIMING-MODE-INSTANCE",
    "MACHINE",
    "ABSTRACT-ACCESS-POINT",
    "COMM-CONNECTOR-PORT",
    "EID-USE-CONFIG-VALUE",
    "LT",
    "PC-AFFECTS-LT-AND-PB",
    "IDSM-QUALIFIED-EVENT-RECEIVER-MAPPING",
    "IEEE802-11P",
    "DLT-CONTEXT",
    "J-1939-TP-CONFIG",
    "FUNCTIONAL-CLUSTER-INTERACTS-WITH-DIAGNOSTIC-EVENT-MAPPING",
    "TN",
    "FLEXRAY-AR-TP-CONFIG",
    "CYCLE-REPETITION-1",
    "CRYPTO-SERVICE-PRIMITIVE",
    "DIAGNOSTIC-DO-IP-CUSTOM-PAYLOAD-RX-PORT-MAPPING",
    "CONSTANT-SPECIFICATION",
    "ABSTRACT-SERVICE-INSTANCE",
    "LOGICAL-SUPERVISION",
    "FORGET",
    "CAN-TP-CONFIG",
    "CAN-BE-TERMINATED-AND-RESTARTED",
    "DIAGNOSTIC-DO-IP-CUSTOM-PAYLOAD-RX-INTERFACE",
    "CP-SOFTWARE-CLUSTER-RESOURCE",
    "DDS-CP-PROVIDED-SERVICE-INSTANCE",
    "ARRAY",
    "ACK-WITHOUT-RT",
    "ROTATE-180",
    "ANALYZED-EXECUTION-TIME",
    "RM",
    "DIAGNOSTIC-REQUEST-UPLOAD",
    "SYSTEM-SUPPLIER-BOOT",
    "TI",
    "PRE-COMPILE-TIME",
    "EXTERNAL-TRIGGER-OCCURRED-EVENT",
    "MAC-SEC-BYPASSED-COMMUNICATION",
    "CAPTURE-SYNCHRONOUSLY-TO-REPORTING",
    "SERVICE-EVENT-DEPLOYMENT",
    "MAPPING-SCOPE-CORE",
    "SYMMETRIC-KEY",
    "APPLICATION-ACTION-ITEM",
    "NO-KEEP",
    "ABSTRACT-CRYPTO-KEY-SLOT-TO-PORT-PROTOTYPE-MAPPING",
    "OBD-DRIVING-CYCLE",
    "PERSISTENCY-REDUNDANCY-HANDLING-SCOPE-FILE",
    "E-2-E-PROFILE-CONFIGURATION",
    "PCM",
    "PROCESS-IS-NOT-SELF-TERMINATING",
    "POWER-WINDOW-TIME",
    "EVENT-WINDOW-CURRENT-CYCLE",
    "BUILD-TYPE-DEBUG",
    "DATA-RECEIVE-ERROR-EVENT",
    "LIFE-CYCLE-INFO-SET",
    "SOMEIP-SERVICE-INTERFACE",
    "1000BASE-T1",
    "SECURE-ON-BOARD-COMMUNICATION",
    "4-2-2",
    "P-PORT-PROTOTYPE",
    "SOFTWARE-CLUSTER",
    "DIAGNOSTIC-CLEAR-DIAGNOSTIC-INFORMATION-CLASS",
    "ADAPTIVE-SERVICE-SUBSCRIPTION-ACKNOWLEDGE-STARTED",
    "SHOW-NUMBER",
    "DDS-REQUIRED-SERVICE-INSTANCE",
    "UCM",
    "J-1850",
    "AUTOSAR-DATA-PROTOTYPE",
    "CYCLE-REPETITION-16",
    "SOVD-COMPONENT-DESIGN",
    "COM-FIND-SERVICE-GRANT-DESIGN",
    "DIAGNOSTIC-EXTENDED-DATA-RECORD",
    "WRITE",
    "ADAPTIVE-AUTOSAR-APPLICATION",
    "TRACE-SWITCH-CONFIG",
    "AY",
    "SM-INTERACTS-WITH-NM-MAPPING",
    "SDG-REFERENCE",
    "IGNITION",
    "VALID",
    "READ-ONLY",
    "NM-INSTANTIATION",
    "DIAGNOSTIC-READ-DATA-BY-PERIODIC-ID",
    "DEADLINE-SUPERVISION",
    "INTRUSION-DETECTION-SECURITY-MANAGEMENT",
    "REPORT-MOST-RECENT-DTC-ON-STATUS-CHANGE",
    "BINARY-MANIFEST-PROVIDE-RESOURCE",
    "COUPLING-PORT-TRAFFIC-CLASS-ASSIGNMENT",
    "GLOBAL-TIME-ETH-SLAVE",
    "NV-BLOCK-SW-COMPONENT-TYPE",
    "DIAGNOSTIC-INFO-TYPE",
    "DIAGNOSTIC-SOVD-UPDATE-PORT-MAPPING",
    "OVERRIDE",
    "SERVICE-INTERFACE-FIELD-MAPPING",
    "SWITCH-STREAM-IDENTIFICATION",
    "SERVER-CALL-POINT",
    "DIAGNOSTIC-TROUBLE-CODE-UDS-TO-TROUBLE-CODE-OBD-MAPPING",
    "DLT-APPLICATION",
    "DIAGNOSTIC-INPUT-OUTPUT-CONTROL-GENERIC-INTERFACE",
    "BSW-MGR-NEEDS",
    "VAR-NO-INIT",
    "TRANSFORMATION-PROPS-TO-SERVICE-INTERFACE-ELEMENT-MAPPING",
    "FLEXRAY-CLUSTER",
    "SHARED",
    "ALL-PARTIAL-NETWORKS-ACTIVE",
    "USER-DEFINED-SERVICE-INSTANCE-TO-MACHINE-MAPPING",
    "PROVIDED-USER-DEFINED-SERVICE-INSTANCE",
    "SECURE-COMMUNICATION-DEPLOYMENT",
    "ETP",
    "TD-EVENT-VFB-REFERENCE",
    "ABSTRACT-MESSAGE-TO-SECURE-CHANNEL-MAPPING",
    "TRIGGER-RELEASED",
    "DIAGNOSTIC-DO-IP-GROUP-IDENTIFICATION-PORT-MAPPING",
    "DIAGNOSTIC-TEST-ROUTINE-IDENTIFIER",
    "DIAGNOSTIC-SECURITY-LEVEL",
    "APPLICATION-ARRAY-ELEMENT",
    "MULTIPLEXED-I-PDU",
    "TRANSLATION-START",
    "DZ",
    "J-1939-RM-OUTGOING-REQUEST-SERVICE-NEEDS",
    "PRIVATE-KEY",
    "REPORT-AFTER-INIT",
    "PGWIDE",
    "TUNNEL",
    "TD-EVENT-COMPLEX",
    "PA",
    "CONSISTENCY-MECHANISM-REQUIRED",
    "AP-SOMEIP-TRANSFORMATION-PROPS",
    "DIAGNOSTIC-PROVIDED-DATA-MAPPING",
    "UCM-RETRY-STRATEGY",
    "ABSTRACT-MAC-SEC-COMMUNICATION",
    "DIAGNOSTIC-FIM-ALIAS-EVENT-GROUP-MAPPING",
    "TP-CONNECTION-IDENT",
    "ACCEPT-CONFIGURED",
    "BH",
    "POLY",
    "ETH-IP-PROPS",
    "APMC-DEFINITION-COLLECTION",
    "ADAPTIVE-MODULE-INSTANTIATION",
    "DIAGNOSTIC-REQUEST-ROUTINE-RESULTS",
    "OPERATION-CALLED",
    "APMC-PARAMETER-DEF",
    "RETURN-ON-EVENT-CLEARED",
    "ADAPTIVE-SERVICE-FIND-STARTED",
    "CAN-BRIEF",
    "SUPERVISED-ENTITY-NEEDS",
    "NEVER",
    "J-1939-NM--SVCA",
    "REMOVE",
    "TD-EVENT-BSW-MODE-DECLARATION",
    "ECU-MAPPING",
    "PDU-R",
    "ACL-OPERATION",
    "J-1939-NM--CCA",
    "DIAGNOSTIC-SOVD-CONFIGURATION-PORT-MAPPING",
    "DIAGNOSTIC-EXTENDED-DATA-RECORD-INTERFACE",
    "SMPTE-338",
    "UDP-CHECKSUM-ENABLED",
    "PC-AFFECTS-LT",
    "TASK",
    "FALLBACK-TO-NON-TLS-CONNECTION",
    "SW-SYSTEMCONSTANT-VALUE-SET",
    "SUPERVISION-CHECKPOINT",
    "STATE-MANAGEMENT-ENTER-SUSPEND-TO-RAM-ACTION-ITEM",
    "BAM",
    "ML",
    "VAR-FAST",
    "DIAGNOSTIC-INDICATOR-NEEDS",
    "TIME-SERVICE",
    "TLS-CONNECTION-GROUP",
    "ON-ENTRY",
    "MODE-INTERFACE-MAPPING",
    "UCM-DESCRIPTION",
    "COM-GRANT-DESIGN",
    "2",
    "CP",
    "ICV-SUPPORTED",
    "DDS-CP-SERVICE-INSTANCE",
    "INSTANCE-ID",
    "CUSTOM-CPP-IMPLEMENTATION-DATA-TYPE",
    "DIAGNOSTIC-AUTHENTICATION-INTERFACE",
    "PLATFORM-HEALTH-MANAGEMENT-INTERFACE",
    "DIAGNOSTIC-FIM-ALIAS-EVENT-MAPPING",
    "IS-EXPIRED",
    "ABSTRACT-CRYPTO-KEY-SLOT-INTERFACE",
    "GET",
    "ACK-WITH-RT",
    "SW-MC-BASE-TYPE",
    "VIEW-MAP-SET",
    "NO-TRUSTED-PLATFORM-SUPPORT",
    "EOC-EXECUTABLE-ENTITY-REF-ABSTRACT",
    "STATE-MANAGEMENT-NM-ACTION-ITEM",
    "DEFAULT-MODE",
    "NEW-IS-GREATER",
    "DIAGNOSTIC-READ-DTC-INFORMATION-CLASS",
    "STATE-MANAGEMENT-ERROR-INTERFACE",
    "APMC-CONTAINER-ELEMENT-DEF",
    "IS-GREATER-THAN-OR-EQUAL",
    "TRIGGER",
    "DDS-CP-PARTITION",
    "HUB",
    "APPLICATION-COMPOSITE-DATA-TYPE",
    "SERVICE-SW-COMPONENT-TYPE",
    "MANUFACTURING",
    "CONSUMED-SERVICE-INSTANCE",
    "FLEXRAY-PHYSICAL-CHANNEL",
    "CALIBRATION-VARIABLES",
    "CYCLE-REPETITION-40",
    "ATP-CLASSIFIER",
    "SDG-ABSTRACT-PRIMITIVE-ATTRIBUTE",
    "DIAGNOSTIC-J-1939-SPN",
    "ALLOW",
    "RESPONSE-SYNCHRONIZATION",
    "SUSPEND-TO-RAM-SATELLITE-INTERFACE",
    "TRANSFORMATION-PROPS-TO-SERVICE-INTERFACE-ELEMENT-MAPPING-SET",
    "CP-SW-CLUSTER-RESOURCE-TO-DIAG-FUNCTION-ID-MAPPING",
    "DIAGNOSTIC-SOVD-CONFIG-CONTENT-MAPPING",
    "KO",
    "CRYPTO-KEY-SLOT",
    "SECURITY-EVENT-REPORT-TO-SECURITY-EVENT-DEFINITION-MAPPING",
    "ALL-SUPPORTED-DTCS",
    "NO-HEADER",
    "SYNCHRONIZED-TIME-BASE-CONSUMER",
    "MESSAGE-TO-CAN-SEC-SECURE-CHANNEL-MAPPING",
    "FDBAM",
    "IEEE-1722-TP-ACF-BUS",
    "DROP-FRAME",
    "ECUC-ABSTRACT-REFERENCE-DEF",
    "COMPOSITION-PORT-TO-EXECUTABLE-PORT-MAPPING",
    "SECURE-COM-PROPS-SET",
    "CYCLE-REPETITION-10",
    "INDICATE",
    "BAYER-GBRG",
    "APMC-UPSTREAM-DOC-INSTANCE-REFERENCE-DEF",
    "APMC-PARAM-CONF-CONTAINER-DEF",
    "IN",
    "SOFTWARE-CLUSTER-DESIGN",
    "ECC",
    "DEVELOPMENT-ERROR-TRACER",
    "SEARCH-FOR-ALL",
    "CYCLIC-AND-ON-CHANGE",
    "ANY",
    "GENERIC-TP-CONNECTION",
    "ASYMMETRIC-FROM-BYTE-ARRAY",
    "SDG-CLASS",
    "ACTIVE",
    "ON-TRANSITION",
    "COUPLING-ELEMENT-ABSTRACT-DETAILS",
    "ADAPTIVE-FIELD-GETTER-CALLED",
    "NFOLD",
    "GLOBAL-TIME-MASTER",
    "IEEE-1722-TP-ACF-CAN",
    "BT-REC-709",
    "CLOSED",
    "SECURE-COMMUNICATION-FRESHNESS-PROPS",
    "SIGNAL-BASED",
    "INT-24-BIT",
    "DOES-NOT-USE-LOGGING",
    "SU",
    "DIAGNOSTIC-VERIFY-CERTIFICATE-UNIDIRECTIONAL",
    "DIAGNOSTIC-ENV-SWC-MODE-ELEMENT",
    "APPLICATION-DEFERRED-DATA-TYPE",
    "CLIENT-VERIFY",
    "STATE-MANAGEMENT-SYNC-ACTION-ITEM",
    "TRAP",
    "UCM-MASTER-MODULE-INSTANTIATION",
    "KEYWORD",
    "DIAGNOSTIC-STORAGE-CONDITION-GROUP",
    "IDSM-ABSTRACT-PORT-INTERFACE",
    "CYCLE-REPETITION-32",
    "LIN-FRAME",
    "NO-PROTECTION",
    "POST-BUILD-VARIANT-CRITERION",
    "CP-SOFTWARE-CLUSTER-TO-RESOURCE-MAPPING",
    "V-2-X-ACTIVE-SUPPORTED",
    "BSW-ASYNCHRONOUS-SERVER-CALL-POINT",
    "TIP",
    "ACCESS-PERMISSION-INSTANCE-OVERRIDES-CLASS",
    "V-2-X-DATA-MANAGER-NEEDS",
    "IEEE-1722-RAW-DATA-STREAM-PRODUCER-MAPPING",
    "SENSOR-ACTUATOR-SW-COMPONENT-TYPE",
    "AR-PACKAGE",
    "DIAGNOSTIC-DO-IP-ACTIVATION-LINE-PORT-MAPPING",
    "AP-APPLICATION-ENDPOINT",
    "NEW-IS-GREATER-OR-EQUAL",
    "APPLICATION-SW-COMPONENT-TYPE",
    "CVC",
    "CRYPTO-JOB",
    "LO",
    "COM-METHOD-GRANT-DESIGN",
    "DO-IP-INTERFACE",
    "CANCEL-CAMPAIGN",
    "DIAGNOSTIC-DO-IP-TRIGGER-VEHICLE-ANNOUNCEMENT-INTERFACE",
    "NOT-DEFINED",
    "DIAGNOSTIC-SOVD-COMPOSITE-CONTENT-ELEMENT",
    "ETHERNET-RAW-DATA-STREAM-GRANT",
    "SECURE-COMMUNICATION-AUTHENTICATION-PROPS",
    "FUNCTION-GROUP-PORT-MAPPING",
    "DLT-LOG-CHANNEL-TO-PROCESS-MAPPING",
    "COM-TRIGGER-GRANT",
    "NM-HANDLE-TO-FUNCTION-GROUP-STATE-MAPPING",
    "DO-IP-GID-NEEDS",
    "DLT-LOG-CHANNEL-DESIGN-TO-PROCESS-DESIGN-MAPPING",
    "LT-AFFECTS-PB",
    "COM-OFFER-SERVICE-GRANT",
    "CYCLE-REPETITION-8",
    "CAN-FD",
    "WATCHDOG-PHM-ACTION-ITEM",
    "WORST-CASE-HEAP-USAGE",
    "TCP-OPTION-FILTER-LIST",
    "EVENT-STORAGE-DISABLED",
    "OBD-INFO-SERVICE-NEEDS",
    "KU",
    "REQUIRED-SERVICE-INSTANCE-TO-SW-CLUSTER-DESIGN-R-PORT-PROTOTYPE-MAPPING",
    "TRIGGERED-ON-CHANGE",
    "SERVICE-INTERFACE-TRIGGER-MAPPING",
    "COM-MGR-USER-NEEDS",
    "APMC-UPSTREAM-DOC-FOREIGN-REFERENCE-DEF",
    "DATA-FORMAT-ELEMENT-REFERENCE",
    "NOT-SENT",
    "BAMCMDT",
    "NO-SHOW-TYPE",
    "IS-RELEVANT",
    "MEMORY-USAGE",
    "APMC-ABSTRACT-FOREIGN-REFERENCE-DEF",
    "LOGIC-ADDRESS",
    "PHM-RECOVERY-ACTION-INTERFACE",
    "SW-SERVICE-PROTOTYPE",
    "DIAGNOSTIC-MONITOR-INTERFACE",
    "APMC-IP-V6-ADDRESS-PARAM-DEF",
    "EOC-EXECUTABLE-ENTITY-REF-GROUP",
    "PHYSICAL-ADDRESS",
    "SHOW-CONTENT",
    "STD_AXIS",
    "CUSTOM",
    "LINKER",
    "DIAGNOSTIC-REQUEST-CONTROL-OF-ON-BOARD-DEVICE",
    "INTERGRITY-AND-CONFIDENTIALITY",
    "ROTATE-90-CCW",
    "48-KHZ",
    "DEPENDENCY-ON-ARTIFACT",
    "PORT",
    "STATE-MANAGEMENT-ACTION-ITEM",
    "TLS-DEPLOYMENT",
    "LOW",
    "J-1939-REQUEST-MANAGER",
    "FLOAT-32",
    "ON-COMPARISON-OF-VALUES",
    "OPERATION-CALL-RESPONSE-SENT",
    "APMC-STRONG-REVISION-LABEL-PARAM-VALUE",
    "TIME",
    "XH",
    "ACTIVATE",
    "DIAGNOSTIC-AGING",
    "NO-CONSISTENCY-MECHANISM",
    "UCM-STEP",
    "CP-SOFTWARE-CLUSTER-COMMUNICATION-RESOURCE",
    "CENTER",
    "TTCAN-PHYSICAL-CHANNEL",
    "SWC-IMPLEMENTATION",
    "10BASE-T1S",
    "GRANT",
    "J-19398",
    "PARTITION",
    "NO-SHOW-PAGE",
    "APMC-URI-PARAM-VALUE",
    "GATEWAY",
    "START-ON-BOOT",
    "MASTER-ECU",
    "NM-NETWORK-HANDLE",
    "ECUC-INTEGER-PARAM-DEF",
    "STACK-USAGE",
    "REGULAR",
    "UNSPECIFIED",
    "INTERRUPT-CAT-1",
    "WRONG-TRIGGER",
    "UCM-SUBORDINATE-MODULE-INSTANTIATION",
    "DIAGNOSTIC-AUTHENTICATION-CONFIGURATION",
    "CONTINUOUS-ON-MODE",
    "FIXED",
    "SHOW-LONG-NAME",
    "FUNCTIONAL",
    "DTC-STATUS-CHANGE-NOTIFICATION-NEEDS",
    "DIAGNOSTIC-IUMPR-DENOMINATOR-GROUP",
    "RESET-VM",
    "PERSISTENT",
    "PERSISTENCY-KEY-VALUE-STORAGE-INTERFACE",
    "AND",
    "COMPOSITE-INTERFACE",
    "SIGNAL-SERVICE-TRANSLATION-EVENT-PROPS",
    "CAN-TP-CHANNEL",
    "MAC-SEC-PARTICIPANT-SET",
    "VARIANT-LINK-TIME",
    "SYSTEM-MAPPING",
    "SW-MC-FRAME",
    "MODE-DECLARATION-GROUP",
    "I-SIGNAL-PORT",
    "SERVER-MAC-VERIFY",
    "ERROR-CORRECTION",
    "APMC-REFERENCE-VALUE",
    "SERVICE-INTERFACE-MAPPING-SET",
    "MIN",
    "DIAGNOSTIC-START-ROUTINE",
    "SUPPLIER",
    "CAN-TP-NODE",
    "SK",
    "STATE-MANAGEMENT-DIAG-TRIGGER-INTERFACE",
    "DEFLATE",
    "HW-CATEGORY",
    "SOFTWARE-PACKAGE-STEP",
    "PRIMITIVE-ATTRIBUTE-TAILORING",
    "CONTENTFILTER",
    "NO-SLOPPY",
    "CRYPTO-SERVICE-CERTIFICATE",
    "ROTATE-90-CCW-FIT-TO-TEXT",
    "SIGNAL-BASED-FIRE-AND-FORGET-METHOD-TO-I-SIGNAL-TRIGGERING-MAPPING",
    "J-1939-DCM-DM-19-SUPPORT",
    "BSW-MODULE-ENTITY-TERMINATED",
    "PHM-SUPERVISION",
    "COM-AXIS",
    "BSW-SCHEDULE-EVENT",
    "OBD",
    "FUNCTIONAL-CAN-FD",
    "ICV-OPTIONAL",
    "SN",
    "VEHICLE-ROLLOUT-STEP",
    "USE-FIRST-CONTEXT-DATA",
    "ADAPTIVE-SERVICE-SUBSCRIPTION-STARTED",
    "DIAGNOSTIC-TROUBLE-CODE-UDS",
    "DLT-LOG-CHANNEL-DESIGN",
    "RN",
    "BSW-MODULE-DESCRIPTION",
    "DIAGNOSTIC-ACCESS-PERMISSION",
    "GENERAL-PURPOSE-CONNECTION",
    "EXTEND",
    "DDS-SERVICE-INSTANCE-OPERATION-CP",
    "V-2-X-FAC-USER-NEEDS",
    "CP-SOFTWARE-CLUSTER-RESOURCE-POOL",
    "SW-GENERIC-AXIS-PARAM-TYPE",
    "KS",
    "ERROR",
    "IPSEC",
    "DIAGNOSTIC-EDR-DATA-PROVIDER-MAPPING",
    "BINARY-MANIFEST-META-DATA-FIELD",
    "DIAGNOSTIC-LOG-AND-TRACE",
    "CAN-20",
    "50",
    "SEARCH-FOR-ANY",
    "RUNNABLE-ENTITY",
    "TIMING-CONDITION",
    "APMC-REVISION-LABEL-PARAM-DEF",
    "PRECONFIGURED-CONFIGURATION",
    "DIAGNOSTIC-SERVICE-DATA-IDENTIFIER-PORT-MAPPING",
    "PRODUCER",
    "AMBER-WARNING",
    "SOMEIP-SD-SERVER-EVENT-GROUP-TIMING-CONFIG",
    "TLV-DATA-ID-DEFINITION-SET",
    "IEEE-1722-TP-CRF-CONNECTION",
    "RES_AXIS",
    "PAYLOAD-AS-ARRAY",
    "APMC-NUMERICAL-PARAM-VALUE",
    "XREF-TARGET",
    "FUNCTION-INHIBITION-NEEDS",
    "WONT-RECEIVE",
    "CONFIRMED-DTC-BIT",
    "EXECUTABLE-GROUP",
    "CAN-SEC-SECURE-CHANNEL",
    "MONITOR-MODE",
    "REACTION",
    "SOMEIP-EVENT",
    "INCLUDE-BUT-DO-NOT-START",
    "DIAGNOSTIC-ENABLE-CONDITION",
    "MEMORY-SECTION",
    "CRYPTO-INTERFACE",
    "MACRO",
    "KEEP-LAST",
    "DIAGNOSTIC-OPERATION-CYCLE",
    "IEEE802-1AS",
    "DATA-FORMAT-ELEMENT-SCOPE",
    "LIN-TP-NODE",
    "ENABLED",
    "TD-EVENT-SERVICE-INSTANCE-EVENT",
    "IMPLEMENTATION",
    "AUTO",
    "16-KHZ",
    "APMC-URI-INSTANCE-REFERENCE-VALUE",
    "ALWAYS",
    "CP-SW-CLUSTER-RESOURCE-TO-DIAG-DATA-ELEM-MAPPING",
    "AP",
    "PLATFORM-PHM-ACTION-ITEM",
    "ETH-TCP-IP-PROPS",
    "SINGLE-OCCURRENCE",
    "SV",
    "TIME-SYNC-MODULE-INSTANTIATION",
    "HINT",
    "DIAGNOSTIC-READ-MEMORY-BY-ADDRESS",
    "COLDSTART",
    "EVENT-ACCEPTANCE-ENABLED",
    "SERVICE-INTERFACE-ELEMENT-MAPPING",
    "SYNCHRONIZED-TIME-BASE-PROVIDER",
    "IEEE-1722-TP-ACF-BUS-PART",
    "FUNCTIONAL-CLUSTER-TO-DLT-LOG-SINK-MAPPING",
    "TD-EVENT-TRIGGER",
    "DEVELOPMENT",
    "VERBOSE",
    "FALSE",
    "MR",
    "BSW-TIMING-EVENT",
    "ECUC-CHOICE-CONTAINER-DEF",
    "SOMEIP-SD-CLIENT-EVENT-GROUP-TIMING-CONFIG",
    "ATP-STRUCTURE-ELEMENT",
    "DIAGNOSTIC-EVENT-TO-DEBOUNCE-ALGORITHM-MAPPING",
    "IEEE-1722-ACF-BUS-RAW-DATA-STREAM-CONSUMER-MAPPING",
    "COMMAND-LINE-SIMPLE-FORM",
    "DDS-CP-CONFIG",
    "CLIENT-SERVER-INTERFACE-MAPPING",
    "TCP-OPTION-FILTER-SET",
    "N-PDU",
    "SCHEDULE-VARIANT-4",
    "ROTATE-180-LIMIT-TO-TEXT",
    "PRESENTATION-CONTINUOUS",
    "BSW-SERVICE-DEPENDENCY-IDENT",
    "SOMEIP-SD-CLIENT-SERVICE-INSTANCE-CONFIG",
    "SIGN",
    "MULTILANGUAGE-REFERRABLE",
    "BI",
    "176-4-KHZ",
    "DIAGNOSTIC-ABSTRACT-ROUTINE-INTERFACE",
    "GLOBAL-SUPERVISION-ENTITY",
    "SYNCHRONIZED-MASTER-TIME-BASE",
    "REQUIRES-CALLBACK-EXECUTION",
    "CLIENT-SERVER-INTERFACE-TO-BSW-MODULE-ENTRY-BLUEPRINT-MAPPING",
    "BSW-MODULE-ENTITY-ACTIVATED",
    "VOLATILE",
    "MULTICORE-REENTRANT",
    "CLIENT-SERVER-INTERFACE",
    "ABSTRACT-IMPLEMENTATION-DATA-TYPE-ELEMENT",
    "NO-SHOW-CONTENT",
    "DIAGNOSTIC-CONDITION-GROUP",
    "WAIT-POINT",
    "FILTERED",
    "TLS-13",
    "IEEE-1722-TP-RVF-CONNECTION",
    "BSW-M-ENTRY-CALLED",
    "APMC-ENUMERATION-LITERAL-DEF",
    "DIAGNOSTIC-MULTIPLE-RESOURCE-INTERFACE",
    "SESSION-HANDLING-ACTIVE",
    "SYNCHRONOUS-SERVER-CALL-POINT",
    "REDUNDANT-PER-ELEMENT",
    "MODE-DECLARATION-GROUP-PROTOTYPE",
    "DIAGNOSTIC-EXTENDED-DATA-RECORD-ELEMENT",
    "PERSISTENCY-INTERFACE-ELEMENT",
    "DE",
    "KEY-SERVER",
    "ERROR-TRACER",
    "SOMEIP-SERVICE-INTERFACE-DEPLOYMENT",
    "INIT-EVENT",
    "BUILD",
    "PERSISTENCY-REDUNDANCY-HANDLING-SCOPE-DATABASE",
    "DECREASING",
    "ISO-14229--1",
    "EID-USE-API",
    "RAPID-PROTOTYPING-SCENARIO",
    "FIRE-AND-FORGET-METHOD-MAPPING",
    "AGE",
    "ECUC-VALUE-COLLECTION",
    "PHM-ACTION-LIST",
    "USER",
    "DIAGNOSTIC-AUTH-TRANSMIT-CERTIFICATE-MAPPING",
    "INFINITE-TIME-TO-RESPONSE",
    "INTERPOLATION-ROUTINE-MAPPING-SET",
    "DIAGNOSTIC-IO-CONTROL-CLASS",
    "OPTIONS",
    "CRYPTO-SERVICE-NEEDS",
    "LINK-TIME",
    "HY",
    "SOMEIP-METHOD-DEPLOYMENT",
    "VLAN-CONFIG",
    "MONOTONOUS",
    "TESTED-AND-FAILED",
    "NO-RETURN-VALUE-PROVIDED",
    "JI",
    "ABSTRACT-REQUIRED-PORT-PROTOTYPE",
    "SOVD-MODULE-INSTANTIATION",
    "POST",
    "BSW-ASYNCHRONOUS-SERVER-CALL-RETURNS-EVENT",
    "APPLICATION-PRIMITIVE-DATA-TYPE",
    "REPLACE",
    "CYCLE-REPETITION-4",
    "ISO-11992--4",
    "STATIC-OR-DYNAMIC-PART-TRIGGER",
    "ASYMMETRIC-TO-BYTE-ARRAY",
    "RETURN-ON-EVENT-STOPPED",
    "SS",
    "CONSUMED-PROVIDED-SERVICE-INSTANCE-GROUP",
    "SO-CON-I-PDU-IDENTIFIER",
    "APMC-ENUMERATION-PARAM-DEF",
    "TD-EVENT-FR-CLUSTER-CYCLE-START",
    "DIAGNOSTIC-SOVD-CONFIGURATION-INTERFACE",
    "SWC-BSW-MAPPING",
    "TX-TRIGGER-MERGED",
    "IDS-DESIGN",
    "EXERCISE",
    "DIAGNOSTIC-DATA-IDENTIFIER",
    "ADDR-METHOD-SHORT-NAME-AND-ALIGNMENT",
    "TK",
    "ITALIC",
    "APMC-UPSTREAM-DOC-FOREIGN-REFERENCE-VALUE",
    "STATUS-BIT-AGING-AND-DISPLACEMENT",
    "SERVICE-INTERFACE-EVENT-MAPPING",
    "J-19395",
    "4-1-1",
    "USER-DEFINED-FIELD-DEPLOYMENT",
    "VARIANT-POST-BUILD",
    "1-001",
    "4-4-4-4",
    "BSW-COMPOSITION-TIMING",
    "IDSM-RATE-LIMITATION",
    "1",
    "DDS-DOMAIN-RANGE",
    "CRYPTO-SERVICE-MANAGER",
    "DIAGNOSTIC-CONNECTION",
    "ETHERNET-NETWORK-CONFIGURATION",
    "TD-EVENT-I-SIGNAL",
    "ADAPTIVE-FIREWALL-TO-PORT-PROTOTYPE-MAPPING",
    "MIXED-29-BIT",
    "DIAGNOSTIC-IO-CONTROL",
    "REPORTS-EXECUTION-STATE",
    "PROCESS-EXECUTION-ERROR",
    "OCCURENCE",
    "CLIENT-MAC-VERIFY",
    "APMC-URI-FOREIGN-REFERENCE-VALUE",
    "DIAGNOSTIC-COMMUNICATION-MANAGER",
    "BSW-M-ENTRY-CALL-RETURNED",
    "EVENT-COMBINATION-ON-RETRIEVAL",
    "ADAPTIVE-METHOD-CALL-RECEIVED",
    "I-4-G",
    "IDSM-CONTEXT-PROVIDER-MAPPING",
    "DIAGNOSTIC-ECU-RESET-CLASS",
    "TCP",
    "XG-MII",
    "DIAGNOSTIC-DATA-IDENTIFIER-INTERFACE",
    "QUEUED",
    "ABSTRACT-PROVIDED-PORT-PROTOTYPE",
    "DO-IP-ROUTING-ACTIVATION",
    "AVB--IEEE-802--1-AS",
    "KK",
    "COUPLING-PORT-ASYNCHRONOUS-TRAFFIC-SHAPER",
    "TRIGGER-INTERFACE",
    "IS-NOT-RELEVANT",
    "BO",
    "TD-EVENT-VARIABLE-DATA-PROTOTYPE",
    "NTP--RFC-958",
    "BUILD-ACTION-ENVIRONMENT",
    "APMC-UPSTREAM-DOC-INSTANCE-REFERENCE-VALUE",
    "SUSPEND-TO-RAM-TOLERANT",
    "J-1587",
    "APMC-ABSTRACT-INSTANCE-REFERENCE-VALUE",
    "CRYPTO-SIGNATURE-SCHEME",
    "RESPOND-AFTER-RESET",
    "AUTO-IP",
    "STRICTLY-DECREASING",
    "KEY-STORAGE",
    "CONSUMER",
    "1-8",
    "COMPILER",
    "DETERMINISTIC-SYNC-MASTER",
    "ANY-PARTIAL-NETWORK-ACTIVE",
    "ACTION-LIST",
    "SHOW-ALIAS-NAME",
    "PROCESS-DESIGN-TO-MACHINE-DESIGN-MAPPING-SET",
    "MALFUNCTION",
    "SECURITY-EVENT-DEFINITION",
    "DIAGNOSTIC-DO-IP-POWER-MODE-INTERFACE",
    "RTPGE",
    "DIAGNOSTIC-STORAGE-CONDITION-PORT-MAPPING",
    "ADAPTIVE-FIELD-SETTER-CALLED",
    "RPT-EXECUTABLE-ENTITY-EVENT",
    "IMPLEMENTATION-DATA-TYPE-ELEMENT",
    "CAN-CLUSTER",
    "MACHINE-MODE-REQUEST-PHM-ACTION-ITEM",
    "DIAGNOSTIC-PORT-INTERFACE",
    "DIAG-EVENT-DEBOUNCE-COUNTER-BASED",
    "APMC-CONTAINER-REFERENCE-DEF",
    "TRUE",
    "COM-METHOD-GRANT",
    "IS-EQUAL",
    "EL",
    "ICMP",
    "FM-FEATURE",
    "PRIMITIVE",
    "MY",
    "J-1939-RM-INCOMING-REQUEST-SERVICE-NEEDS",
    "BAYER-GRBG",
    "IP-SEC-IAM-REMOTE-SUBJECT",
    "SERIALIZER",
    "SUSPEND-TO-RAM-MODULE-INSTANTIATION",
    "IDSM-INSTANCE",
    "TD-EVENT-TT-CAN-CYCLE-START",
    "FM-FEATURE-MAP-ELEMENT",
    "SR",
    "CYCLE-REPETITION-50",
    "STIMULUS-SYNCHRONIZATION",
    "CRYPTO-NEEDS",
    "DSA",
    "GENERAL-PURPOSE-TIMER-SERVICE-NEEDS",
    "ALIVE-SUPERVISION",
    "EO",
    "TOP",
    "NOTIFICATION",
    "STORE-EVENT",
    "I-SIGNAL-TRIGGERING",
    "CP-SOFTWARE-CLUSTER",
    "32-KHZ",
    "SIGNAL-BASED-METHOD-DEPLOYMENT",
    "PHM-ACTION",
    "DIAGNOSTIC-REQUEST-POWERTRAIN-FREEZE-FRAME-DATA-CLASS",
    "IEEE-1722-ACF-BUS-PART-RAW-DATA-STREAM-CONSUMER-MAPPING",
    "APMC-ABSTRACT-REFERENCE-VALUE",
    "DIAGNOSTIC-GENERIC-UDS-NEEDS",
    "DIAGNOSTIC-J-1939-EXPANDED-FREEZE-FRAME",
    "REQUEST",
    "IDS-COMMON-ELEMENT",
    "NV-RAM-MANAGER",
    "NO",
    "DO-IP-INSTANTIATION",
    "COUPLING-ELEMENT-SWITCH-DETAILS",
    "ON-DTC-STATUS-CHANGE",
    "DIAGNOSTICS-COMMUNICATION-SECURITY-NEEDS",
    "MODE-DECLARATION-MAPPING-SET",
    "SYNCHRONIZATION-POINT-CONSTRAINT",
    "APPLICATION-RECORD-DATA-TYPE",
    "UDP",
    "TIMEOUT",
    "VARIABLE-SIZE",
    "RUNNABLE-ENTITY-VARIABLE-ACCESS",
    "ADAPTIVE-FIELD-NOTIFICATION-RECEIVED",
    "BSW-OS-TASK-EXECUTION-EVENT",
    "PENDING",
    "DIAGNOSTIC-DATA-ELEMENT-INTERFACE",
    "CONFIGURED",
    "DIAGNOSTIC-DO-IP-CUSTOM-PAYLOAD-TX-INTERFACE",
    "I-SIGNAL-AVAILABLE-FOR-RTE",
    "default",
    "NETWORK-ENDPOINT",
    "CAN-COMMUNICATION-CONTROLLER",
    "MAC-SEC-KAY-PARTICIPANT",
    "COMMUNICATION-CONNECTOR",
    "DDS-CP-CONSUMED-SERVICE-INSTANCE",
    "SWC-TO-IMPL-MAPPING",
    "PL",
    "FLEXRAY-COMMUNICATION-CONTROLLER",
    "PRIMARY-ECU",
    "J-193911",
    "CAN-NM-CLUSTER",
    "SLOPPY",
    "AFTERMARKET",
    "CHANNEL-B",
    "DIAGNOSTIC-REQUEST-DOWNLOAD",
    "TD-EVENT-FRAME",
    "DDS-SERVICE-INSTANCE-TO-MACHINE-MAPPING",
    "PDU-TRIGGERING",
    "POSIX-GROUP",
    "INTRA-LET-EOC",
    "SYNC-TIME-BASE-MGR-USER-NEEDS",
    "REST-NUMBER-PROPERTY-DEF",
    "SERVER-MAC-GENERATE",
    "TRACE",
    "MC-GROUP",
    "DIAGNOSTIC-SOVD-CONFIGURATION-BULK-DATA",
    "RES-AXIS",
    "NON-VOLATILE-RAM-MANAGER",
    "SECURE-COMMUNICATION-PROPS-SET",
    "DIAGNOSTIC-J-1939-SW-MAPPING",
    "ADAPTIVE-SERVICE-SUBSCRIPTION-ACKNOWLEDGE-COMPLETED",
    "START",
    "DIAGNOSTIC-MEMORY-DESTINATION-USER-DEFINED",
    "HOST-PORT",
    "PERIODIC-EVENT-TRIGGERING",
    "CRYPTO-ELLIPTIC-CURVE-PROPS",
    "X-MMI",
    "DIAGNOSTIC-FIM-EVENT-GROUP",
    "SECURITY-EVENT-REPORT-INTERFACE",
    "CONFIG-DATA",
    "ACTIVATION-MULTICAST",
    "SIGNATURE",
    "TRACEABLE-TEXT",
    "YCM",
    "CANCEL",
    "TOPBOT",
    "PUBLISHED-INFORMATION",
    "DIAGNOSTIC-CLEAR-RESET-EMISSION-RELATED-INFO-CLASS",
    "CYCLIC",
    "SOVD-SERVER-DESIGN",
    "DIAGNOSTIC-MEMORY-DESTINATION-MIRROR",
    "ETHERNET-PRIORITY-REGENERATION",
    "PROVIDED-SERVICE-INSTANCE",
    "1-1-001",
    "PERSISTENCY-KEY-VALUE-STORAGE",
    "MOST-SIGNIFICANT-BYTE-LAST",
    "ALL-INDICES-DIFFERENT-ARRAY-SIZE",
    "LIN-UNCONDITIONAL-FRAME",
    "DCM-I-PDU",
    "REDUNDANT-PER-KEY",
    "ABSTRACT-EVENT",
    "DIAGNOSTIC-SOVD-CONTENT",
    "CM-MODULE-INSTANTIATION",
    "SDG-DEF",
    "WO",
    "STATE-MANAGEMENT-STATE-NOTIFICATION",
    "ECUC-MODULE-CONFIGURATION-VALUES",
    "120",
    "LAST-FAILED",
    "HIGH",
    "MONO",
    "PARAMETER-ACCESS",
    "EVAPPURGEFLOW",
    "ADAPTIVE-PLATFORM-SERVICE-INSTANCE",
    "CRYPTO-CERTIFICATE-INTERFACE",
    "WRITE-ONLY",
    "APP-OS-TASK-PROXY-TO-ECU-TASK-PROXY-MAPPING",
    "SECURITY-EVENT-CONTEXT-DATA-ELEMENT",
    "DIAGNOSTIC-MULTIPLE-CONDITION-PORT-MAPPING",
    "DEFERRED",
    "UPDATE",
    "ENHANCED-TRAFFIC-SHAPER",
    "APMC-BOOLEAN-PARAM-DEF",
    "NA",
    "ADAPTIVE-SERVICE-OFFER-STARTED",
    "5000BASE-T1",
    "SOMEIP-EVENT-GROUP",
    "SA",
    "DIAGNOSTIC-MULTIPLE-MONITOR-INTERFACE",
    "TRANSFORMATION-PROPS",
    "EXTERNAL-TRIGGERING-POINT-IDENT",
    "FM-FEATURE-SELECTION",
    "DIAGNOSTIC-CONDITION-INTERFACE",
    "TD-EVENT-VFB-PORT-GROUP",
    "ROTATE-90-CW",
    "FM-FEATURE-MODEL",
    "FUNCTIONAL-CLUSTER-INTERACTS-WITH-FUNCTIONAL-CLUSTER-MAPPING",
    "LV",
    "DIAGNOSTIC-DO-IP-ACTIVATION-LINE-INTERFACE",
    "TD-CP-SOFTWARE-CLUSTER-MAPPING",
    "IS-STOPPED",
    "APPLICATION-ONLY",
    "CRYPTO-KEY-SLOT-INTERFACE",
    "RELIABLE",
    "RESTART",
    "VENDOR-SPECIFIC-SERVICE-NEEDS",
    "PLATFORM-ACTION-ITEM",
    "XCP-PDU",
    "ETHERNET-RAW-DATA-STREAM-SERVER-MAPPING",
    "DDS-SERVICE-INSTANCE-EVENT-CP",
    "DATA-WRITE-COMPLETED-EVENT",
    "J-1939-NM--AAC",
    "DIAGNOSTIC-DTC-INFORMATION-INTERFACE",
    "NON-EMMISSION-RELATED-DTC",
    "PHYSICAL-DIMENSION-MAPPING-SET",
    "RECORD-VALUE-FIELD",
    "5",
    "ECUC-DESTINATION-URI-DEF-SET",
    "INLINE",
    "MAC-SEC-CONNECTIVITY-ASSOCIATION",
    "PORT-INTERFACE-MAPPING",
    "X-MII",
    "COUPLING-PORT-STRUCTURAL-ELEMENT",
    "UDS",
    "HOOK",
    "EVENT-COMBINATION-ON-STORAGE",
    "PRIO-OCC",
    "BUS-MIRROR-CHANNEL-MAPPING-IP",
    "LATENCY-TIMING-CONSTRAINT",
    "DIAGNOSTIC-EVENT-MANAGER",
    "RPT-SERVICE-POINT",
    "DIAGNOSTIC-DOWNLOAD-INTERFACE",
    "SO",
    "SWC-MODE-SWITCH-EVENT",
    "END-TO-END-PROTECTION-VARIABLE-PROTOTYPE",
    "BSW-MODULE-CLIENT-SERVER-ENTRY",
    "CALIBRATION-ONLINE",
    "DIAGNOSTIC-TEST-RESULT",
    "IEEE802-1AS-AUTOSAR",
    "MODE-SWITCH-POINT",
    "TD-EVENT-SLLET-PORT",
    "BLOCK",
    "TD-EVENT-COM",
    "SINGLE-CORE-REENTRANT",
    "NM-INTERACTS-WITH-SM-MAPPING",
    "FDCMDT",
    "GENERIC-MODULE-INSTANTIATION",
    "BSW-ASYNCHRONOUS-SERVER-CALL-RESULT-POINT",
    "DIAGNOSTIC-DO-IP-ABSTRACT-CUSTOM-PAYLOAD-INTERFACE",
    "FRAME-ETHERNET-RECEIVED-ON-BUS",
    "LIMIT-TO-PAGE",
    "BASIC-SOFTWARE-MODE-MANAGER",
    "TR",
    "SCHEDULE-VARIANT-1",
    "I-SIGNAL-SENT-TO-COM",
    "MODE-DECLARATION-REQUESTED",
    "NM-NODE",
    "MI",
    "CP-SOFTWARE-CLUSTER-MAPPING-SET",
    "DATA-TRANSFORMATION-SET",
    "STATE-MANAGEMEN-PHM-ERROR-INTERFACE",
    "APMC-URI-PARAM-DEF",
    "PHM-HEALTH-CHANNEL-INTERFACE",
    "ARBITRARY-EVENT-TRIGGERING",
    "LOG-AND-TRACE-INSTANTIATION",
    "ETHERNET-RAW-DATA-STREAM-MAPPING",
    "PERSISTENCY-PORT-PROTOTYPE-TO-DEPLOYMENT-MAPPING",
    "NO-STORE-EVENT",
    "DIAGNOSTIC-INHIBIT-SOURCE-EVENT-MAPPING",
    "DIAGNOSTIC-READ-MEMORY-BY-ADDRESS-CLASS",
    "ABSTRACT-SECURITY-IDSM-INSTANCE-FILTER",
    "DIAGNOSTIC-REQUEST-EMISSION-RELATED-DTC-PERMANENT-STATUS-CLASS",
    "APPLICATION-ASSOC-MAP-ELEMENT",
    "SAE-J-2012--DA",
    "USE-VOID",
    "SOVD-GATEWAY-INSTANTIATION",
    "KL",
    "APMC-REVISION-LABEL-PARAM-VALUE",
    "BROAD-R-REACH",
    "DROP",
    "J-19393",
    "SEC-OC-JOB-MAPPING",
    "MACHINE-DESIGN",
    "DIAGNOSTIC-DO-IP-GROUP-IDENTIFICATION-INTERFACE",
    "IDSM-MODULE-INSTANTIATION-TO-CRYPTO-KEY-SLOT-MAPPING",
    "TEST-FAILED-THIS-OPERATION-CYCLE",
    "COMPILE",
    "FLOAT-32-BIT",
    "CAN-TP-ADDRESS",
    "ECUC-ABSTRACT-INTERNAL-REFERENCE-DEF",
    "INTERRUPT-CAT-2",
    "SIGNAL-BASED-TRIGGER-TO-I-SIGNAL-TRIGGERING-MAPPING",
    "PERSISTENCY-PORT-PROTOTYPE-TO-FILE-ARRAY-MAPPING",
    "UNDEFINED",
    "GLOBAL-TIME-FR-SLAVE",
    "APMC-IP-V6-ADDRESS-PARAM-VALUE",
    "BSW-MODE-MANAGER-ERROR-EVENT",
    "STRING",
    "NO-COM",
    "DELETE",
    "PROCESS-DESIGN-TO-MACHINE-DESIGN-MAPPING",
    "IDSM-REPORTING-MODE-PROVIDER-MAPPING",
    "DIAGNOSTIC-SOVD-OPERATION-PORT-MAPPING",
    "SOFTWARE-CLUSTER-DIAGNOSTIC-DEPLOYMENT-PROPS",
    "DIAGNOSTIC-CONNECTED-INDICATOR",
    "XDOC",
    "WRITE-ONLY-ONCE",
    "GU",
    "TD-EVENT-CYCLE-START",
    "IMPLEMENTATION-PROPS",
    "ECUC-MULTILINE-STRING-PARAM-DEF",
    "DIAGNOSTIC-TROUBLE-CODE-GROUP",
    "DIAGNOSTIC-REQUEST-ON-BOARD-MONITORING-TEST-RESULTS",
    "MASEKD-NEW-EQUALS-X",
    "TX-REF-TRIGGER-GAP",
    "MODE-DECLARATION",
    "INVALID",
    "SLOW-FLASHING-MODE",
    "INLINE-CONDITIONAL",
    "CHARGE-MANAGER-NEEDS",
    "RTE-EVENT-IN-SYSTEM-TO-OS-TASK-PROXY-MAPPING",
    "DIAGNOSTIC-SOVD-SERVICE-VALIDATION-INTERFACE",
    "DEFAULT-TRACE-STATE-DISABLED",
    "DATA-PROTOTYPE-GROUP",
    "NV-BLOCK-DESCRIPTOR",
    "AUTOMATIC",
    "COUPLING-PORT",
    "NM-HANDLE-ACTIVE-TO-FUNCTION-GROUP-STATE",
    "MEASURED-EXECUTION-TIME",
    "VERIFICATION",
    "NETWORK-REPRESENTATION-FROM-COM-SPEC",
    "OEM-BOOT-RESP-APP",
    "TIME-BASE-RESOURCE",
    "DIAGNOSTIC-COMMON-ELEMENT",
    "HW-PIN",
    "IEEE-1722-TP-ACF-CAN-PART",
    "ISO",
    "I-SIGNAL-I-PDU-GROUP",
    "SECURITY-EVENT-THRESHOLD-FILTER",
    "TOPIC-1",
    "VARIABLE-DATA-PROTOTYPE-SENT",
    "DIAGNOSTIC-AUTH-ROLE",
    "DIAGNOSTIC-ROUTINE-INTERFACE",
    "KA",
    "DISABLE",
    "OBD-RATIO-SERVICE-NEEDS",
    "APMC-STRING-PARAM-DEF",
    "FLOAT-64",
    "APPLICATION-RECORD-ELEMENT",
    "IE",
    "ETH-TCP-IP-ICMP-PROPS",
    "CLIENT-ID-DEFINITION-SET",
    "ENABLE",
    "DIAGNOSTIC-MULTIPLE-CONDITION-INTERFACE",
    "8",
    "APPLICATION-INTERFACE",
    "BLUEPRINT-DERIVATION-TIME",
    "FLEXRAY-COMMUNICATION-CONNECTOR",
    "GLOBAL-TIME-SLAVE",
    "OBD-RATIO-DENOMINATOR-NEEDS",
    "DIAGNOSTIC-TROUBLE-CODE",
    "SOMEIP-REMOTE-MULTICAST-CONFIG",
    "FAULT",
    "J-19396",
    "RULE",
    "USER-DEFINED-ETHERNET-FRAME",
    "SECURITY-EVENT-CONTEXT-MAPPING-BSW-MODULE",
    "CLIENT-AUTHENTICATE",
    "TRANSPORT-LAYER-INDEPENDENT-ID-COLLECTION-SET",
    "DATA-CONSTR",
    "DIAGNOSTIC-DO-IP-ENTITY-IDENTIFICATION-PORT-MAPPING",
    "BSW-MODULE-ENTITY-STARTED",
    "PERSISTENCY-DEPLOYMENT-ELEMENT",
    "ACCESS-PERMISSION-SERVICE-CLASS",
    "FRAME-ETHERNET-SENT-ON-BUS",
    "BSW-SCHEDULER-NAME-PREFIX",
    "UPLOADABLE-EXCLUSIVE-PACKAGE-ELEMENT",
    "RPT-LEVEL-3",
    "EVENT-TRIGGERING-CONSTRAINT",
    "STATE-MANAGEMENT-PORT-INTERFACE",
    "UZ",
    "LOCAL-SUPERVISION",
    "TRACE-SWITCH-LOG",
    "TD-EVENT-BSW-INTERNAL-BEHAVIOR",
    "IMMEDIATE",
    "SERIALIZATION-TECHNOLOGY",
    "BSW-DISTINGUISHED-PARTITION",
    "METHOD-MAPPING",
    "BSW-OPERATION-INVOKED-EVENT",
    "DIAG-EVENT-DEBOUNCE-ALGORITHM",
    "ECUC-CONTAINER-DEF",
    "BAYER-BGGR",
    "IS-LESS-THAN-OR-EQUAL",
    "NOT-VALID",
    "ABSTRACT-IMPLEMENTATION-DATA-TYPE",
    "DIAGNOSTIC-DO-IP-POWER-MODE-PORT-MAPPING",
    "LEFT",
    "BMP",
    "DIAGNOSTIC-ABSTRACT-DATA-IDENTIFIER",
    "ADAPTIVE-FIELD-GETTER-COMPLETED",
    "SWC-TO-ECU-MAPPING",
    "BASE-T",
    "DEPENDANT",
    "DIAGNOSTIC-SOVD-OPERATION-INTERFACE",
    "MOST-SIGNIFICANT-BYTE-FIRST",
    "DIAGNOSTIC-SECURITY-EVENT-REPORTING-MODE-MAPPING",
    "REPORT-BEFORE-INIT",
    "SOMEIP-FIELD-DEPLOYMENT",
    "TIMING-EXTENSION",
    "NO-PGWIDE",
    "BE",
    "DEDICATED",
    "MASEKD-NEW-EQUALS-MASKED-OLD",
    "STATIC-PART-TRIGGER",
    "AR",
    "EXECUTABLE-TIMING",
    "DIAGNOSTIC-EVENT-TO-SECURITY-EVENT-MAPPING",
    "EOC-EXECUTABLE-ENTITY-REF",
    "PDU",
    "CONCRETE",
    "LINK-LOCAL",
    "FUNCTIONAL-CLUSTER-INTERACTS-WITH-PERSISTENCY-DEPLOYMENT-MAPPING",
    "ALL",
    "DIAGNOSTIC-VALUE-NEEDS",
    "RUN-ONCE",
    "DIAGNOSTIC-CLEAR-RESET-EMISSION-RELATED-INFO",
    "24",
    "CREATED-BY-INTEGRATOR",
    "RESOURCE-CONSUMPTION",
    "BUILD-ACTION",
    "EVENT-HANDLER",
    "BY-RECEPTION-TIMESTAMP",
    "REFERRABLE",
    "DDS-SERVICE",
    "VENDOR-SPECIFIC",
    "ABSTRACT-SIGNAL-BASED-TO-I-SIGNAL-TRIGGERING-MAPPING",
    "END-2-END-EVENT-PROTECTION-PROPS",
    "SH",
    "DIAGNOSTIC-ABSTRACT-SOVD-CONTENT",
    "IDS-PLATFORM-INSTANTIATION",
    "SERVER-DECRYPT",
    "X-509",
    "COMMUNICATION-CONTROLLER",
    "WATCH-TRIGGER-GAP",
    "LEAF-OF-TARGET-CONTAINER",
    "SCHEDULE-VARIANT-6",
    "DIAGNOSTIC-EVENT-TO-STORAGE-CONDITION-GROUP-MAPPING",
    "AF",
    "DIAGNOSTIC-STORAGE-CONDITION",
    "CRYPTO-SERVICE-KEY",
    "DIAGNOSTIC-SOVD-PROXIMITY-CHALLENGE-PORT-MAPPING",
    "USER-DEFINED",
    "SOVD-ABSTRACT-COMPONENT-DESIGN",
    "COLLECTABLE-ELEMENT",
    "FUNCTION-INHIBITION-AVAILABILITY-NEEDS",
    "SOVD-SYSTEM-DESIGN",
    "J-193910",
    "PORT-ELEMENT-TO-COMMUNICATION-RESOURCE-MAPPING",
    "DONT-INVALIDATE",
    "MODELED",
    "RAW-DATA-STREAM-GRANT",
    "COUPLING-PORT-ENHANCED-TRAFFIC-SHAPER",
    "DATA-SEND-COMPLETED-EVENT",
    "OPERATION-INVOKED-EVENT",
    "IEEE-1722-TP-CONFIG",
    "ABSTRACT-ETHERNET-FRAME",
    "TD-EVENT-I-PDU",
    "FRAME-PORT",
    "CONSTRAINT-TAILORING",
    "API-BASED",
    "NOHREF",
    "VI",
    "DIAGNOSTIC-REQUEST-FILE-TRANSFER-CLASS",
    "PROVIDED-AP-SERVICE-INSTANCE",
    "AA",
    "ATP-TYPE",
    "BSW-INTERNAL-TRIGGER-OCCURRED-EVENT",
    "PTP--IEEE-1588--2008",
    "CONFIDENTIALITY-OFFSET--30",
    "COM-FIELD-GRANT-DESIGN",
    "EXPLICIT",
    "APMC-INSTANCE-REFERENCE-VALUE",
    "WATCH-TRIGGER",
    "PERSISTENCY-FILE-STORAGE",
    "RAW-DATA-STREAM-METHOD-DEPLOYMENT",
    "J-1939-NM--NCA",
    "UNIT",
    "RUNNABLE-ENTITY-STARTED",
    "IW",
    "STATE-MANAGEMENT-PHM-ERROR-INTERFACE",
    "IEEE-1722-TP-ACF-LIN-PART",
    "MASKED-NEW-EQUALS-MASKED-OLD",
    "DO-IP-ROUTING-ACTIVATION-AUTHENTICATION-NEEDS",
    "APMC-REFERENCE-DEF",
    "DIAGNOSTIC-SOVD-FAULT-MEMORY-ACCESS",
    "SYSTEM",
    "REST-ARRAY-PROPERTY-DEF",
    "DIAGNOSTIC-MULTIPLE-MONITOR-PORT-MAPPING",
    "PRESENTATION-DISCRETE",
    "PDU-ACTIVATION-ROUTING-GROUP",
    "TP-ADDRESS",
    "TIME-SYNCHRONIZATION-PURE-LOCAL-INTERFACE",
    "LAST-IS-BEST",
    "DIAGNOSTIC-SECURITY-LEVEL-PORT-MAPPING",
    "NV-DATA-INTERFACE",
    "TRANSPORT-LAYER-INDEPENDENT-INSTANCE-ID",
    "PHM-ABSTRACT-RECOVERY-NOTIFICATION-INTERFACE",
    "STATE-MANAGEMENT-SET-FUNCTION-GROUP-STATE-ACTION-ITEM",
    "CONSTANT-SPECIFICATION-MAPPING-SET",
    "SECURITY-EVENT-AGGREGATION-FILTER",
    "SECURITY-EVENT-FILTER-CHAIN",
    "REF-NON-STANDARD",
    "SPEC-ELEMENT-REFERENCE",
    "END-2-END-METHOD-PROTECTION-PROPS",
    "BASE-TYPE",
    "ADAPTIVE-METHOD-RESPONSE-SENT",
    "USE-ARRAY-BASE-TYPE",
    "EVENT-STORAGE-ENABLED",
    "SECURITY-EVENT-CONTEXT-MAPPING-COMM-CONNECTOR",
    "ABSTRACT-CLASS-TAILORING",
    "NM-CLUSTER",
    "DIAGNOSTIC-PARAMETER-ELEMENT",
    "15",
    "USER-DEFINED-CLUSTER",
    "I-PDU",
    "DO-IP-ROUTING-ACTIVATION-CONFIRMATION-NEEDS",
    "300",
    "EXAMPLE",
    "DIAGNOSTIC-ENABLE-CONDITION-NEEDS",
    "PEER",
    "APPLICATION-MODE-REQUEST-PHM-ACTION-ITEM",
    "PRE-COMPILE",
    "SECOND-TO-FIRST",
    "SW-COMPONENT-TYPE",
    "DIAGNOSTIC-CLEAR-DIAGNOSTIC-INFORMATION",
    "COUPLING-PORT-CREDIT-BASED-SHAPER",
    "APMC-MAC-ADDRESS-PARAM-DEF",
    "DDS-SECURE-GOVERNANCE",
    "STATE-MANAGEMENT-ACTION-LIST",
    "RIGHT",
    "LIN-SPORADIC-FRAME",
    "GLOBAL-TIME-FR-MASTER",
    "TRANSFORMING-I-SIGNAL",
    "READ",
    "XXG-MII",
    "DIAGNOSTIC-COM-CONTROL-INTERFACE",
    "MONOCHROME",
    "DIAGNOSTIC-ENV-MODE-ELEMENT",
    "DIAGNOSTIC-MEMORY-DESTINATION-PORT-MAPPING",
    "APMC-URI-INSTANCE-REFERENCE-DEF",
    "KEEP-EXISTING",
    "OBD-PID-SERVICE-NEEDS",
    "FLEXRAY-NM-CLUSTER",
    "BLOCK-SOURCE",
    "IDS-MGR-NEEDS",
    "INTER-PARTITION-INTRA-ECU",
    "SUPERVISION-MODE",
    "DO-IP-TP-CONFIG",
    "HALF-DUPLEX-MODE",
    "DIAGNOSTIC-IO-CONTROL-NEEDS",
    "DIAGNOSTIC-FIM-FUNCTION-MAPPING",
    "DIAGNOSTIC-ENV-BSW-MODE-ELEMENT",
    "JUSTIFY",
    "STORE-PERSISTENTLY",
    "LISTEN",
    "SERVICE-TIMING",
    "EXACT-OR-ANY-MINOR-VERSION",
    "NOT-AVAILABLE",
    "FI",
    "NO-AFFECT",
    "SECURITY",
    "V-2-X-M-USER-NEEDS",
    "AES-3-32-BIT",
    "TLS-CRYPTO-SERVICE-MAPPING",
    "SOMEIP-DATA-PROTOTYPE-TRANSFORMATION-PROPS",
    "DIAGNOSTIC-PARAMETER-IDENTIFIER",
    "DIAGNOSTIC-READ-DATA-BY-PERIODIC-ID-CLASS",
    "CAPTION",
    "IDSM-TIMESTAMP-PROVIDER-INTERFACE",
    "CRYPTO-KEY-SLOT-TO-CLIENT-PORT-PROTOTYPE-MAPPING",
    "NEW-IS-DIFFERENT",
    "PORT-PROTOTYPE",
    "KY",
    "LEGACY",
    "DIAGNOSTIC-READ-SCALING-DATA-BY-IDENTIFIER-CLASS",
    "SERVER-ENCRYPT",
    "LIN-COMMUNICATION-CONNECTOR",
    "LIN-FRAME-TRIGGERING",
    "NEW-IS-LESS-OR-EQUAL",
    "MODE-DECLARATION-SWITCH-INITIATED",
    "ASYNCHRONOUS",
    "RPT-EXECUTION-CONTEXT",
    "DLT-ARGUMENT-PROPS-SET",
    "ADAPTIVE-FIREWALL-MODULE-INSTANTIATION",
    "PERSISTENCY-REDUNDANCY-HANDLING-SCOPE-ELEMENT",
    "INT-32-BIT",
    "BLINK-OR-CONTINUOUS-ON-MODE",
    "EXCLUSIVE-AREA-NESTING-ORDER",
    "SWC-SERVICE-DEPENDENCY",
    "FUNCTIONAL-ADDRESS",
    "SIDES",
    "TIME-SLAVE",
    "STOP",
    "DO-IP-LOGIC-TESTER-ADDRESS-PROPS",
    "CY",
    "DIAGNOSTIC-CONTRIBUTION-SET",
    "ABSTRACT-RAW-DATA-STREAM-INTERFACE",
    "PNC-MAPPING-IDENT",
    "CALIBRATION-PARAMETER-VALUE-SET",
    "SELECTED",
    "PACKAGEABLE-ELEMENT",
    "SERVER-COM-SPEC-PROPS",
    "GENERIC-ETHERNET-FRAME",
    "ICV-VERIFIED",
    "SHOW-SHORT-NAME",
    "DIAGNOSTIC-COMMUNICATION-MANAGER-NEEDS",
    "APPLICATION-ARRAY-DATA-TYPE",
    "DIAGNOSTIC-ROUTINE-NEEDS",
    "DIAGNOSTIC-READ-DATA-BY-IDENTIFIER",
    "RESET-MACHINE",
    "60",
    "ST",
    "IDSM-CONTEXT-PROVIDER-INTERFACE",
    "JAVA",
    "4-2-2-4",
    "HIERARCHICAL-EOC",
    "TD-EVENT-FRAME-ETHERNET",
    "IMPOSITION-TIME-DEFINITION-GROUP",
    "MULTIPLE",
    "CRYPTO-CERTIFICATE-GROUP-INTERFACE",
    "CANNOT-BE-REMOVED",
    "SYSTEM-COM-SPEC-DEFINITION-SET",
    "SECURED-PDU-HEADER-08-BIT",
    "RW",
    "TIME-SYNCHRONIZATION-MASTER-INTERFACE",
    "TIMING-CONSTRAINT",
    "PURE-LOCAL-TIME-BASE",
    "RPT-LEVEL-2",
    "SDG-AGGREGATION-WITH-VARIATION",
    "USE-LAST-CONTEXT-DATA",
    "APMC-VALUE-COLLECTION",
    "DIAGNOSTIC-SERVICE-DATA-IDENTIFIER-MAPPING",
    "SYNCHRONIZED-TIME-BASE-CONSUMER-INTERFACE",
    "BSW-MODULE-TIMING",
    "TIMING-DESCRIPTION-EVENT",
    "CRYPTO-KEY-SLOT-USAGE-DESIGN",
    "I-PDU-TRIGGERING",
    "OS-TASK-PROXY",
    "MASKED-NEW-EQUALS-X",
    "10",
    "MULTIPLE-OCCURRENCES",
    "TRACED-FAILURE",
    "RAW-DATA",
    "SENDER-RECEIVER-INTERFACE",
    "REQUEST-CALLBACK-TYPE-MANUFACTURER",
    "DIAGNOSTIC-REQUEST-DOWNLOAD-CLASS",
    "JA",
    "APMC-IP-V4-ADDRESS-PARAM-VALUE",
    "J-1939-NM-NODE",
    "PUBLIC-KEY",
    "REST-INTEGER-PROPERTY-DEF",
    "E-2-E-PROFILE-CONFIGURATION-SET",
    "AP-APPLICATION-ERROR-SET",
    "IS-GREATER-OR-EQUAL",
    "20",
    "J-19399",
    "SOMEIP-EVENT-DEPLOYMENT",
    "PERSISTENCY-KEY-VALUE-PAIR",
    "XFILE",
    "WARNING",
    "ECUC-PARAM-CONF-CONTAINER-DEF",
    "LIN-SLAVE-CONFIG-IDENT",
    "DIAGNOSTIC-ABSTRACT-INPUT-OUTPUT-CONTROL-INTERFACE",
    "FM-FEATURE-MAP-ASSERTION",
    "FAILURE-ONLY",
    "SVG",
    "85",
    "ECUC-QUERY",
    "EN",
    "BONJOUR",
    "CHAPTER",
    "DEFAULT-IF-UNDEFINED",
    "DIAGNOSTIC-SOVD-DATA",
    "TD-EVENT-SERVICE-INSTANCE",
    "SERVER-VERIFY",
    "DO-IP-GID-SYNCHRONIZATION-NEEDS",
    "APMC-INTEGER-PARAM-DEF",
    "REST-STRING-PROPERTY-DEF",
    "TP-CONFIG",
    "SECURITY-EVENT-STATE-FILTER",
    "FM-FEATURE-RESTRICTION",
    "SECURITY-EVENT-MAPPING",
    "CRYPTO-KEY-MANAGEMENT-NEEDS",
    "RESOURCE-GROUP",
    "MODE-DECLARATION-SWITCH-COMPLETED",
    "DIAGNOSTIC-EVENT-INTERFACE",
    "STATUS-BIT-NORMAL",
    "DOES-NOT-SUPPORT-BUFFER-LOCKING",
    "SYNC-BASE-TIME-MANAGER",
    "STD-AXIS",
    "PHM-ACTION-ITEM",
    "LA",
    "COMMAND-LINE-LONG-FORM",
    "DIAGNOSTIC-DO-IP-CUSTOM-PAYLOAD-TX-PORT-MAPPING",
    "PROCESSING-STYLE-SYNCHRONOUS",
    "GLOBAL-TIME-ETH-MASTER",
    "FUNCTION-GROUP-MODE-REQUEST-PHM-ACTION-ITEM",
    "TESTED",
    "ECUC-CONTAINER-VALUE",
    "RAW-DATA-STREAM-GRANT-DESIGN",
    "SUSPEND-TO-RAM-NOT-SUPPORTED",
    "EOC-EVENT-REF",
    "CPP",
    "ALL-16-BIT",
    "ICV-NOT-SUPPORTED",
    "DIAGNOSTIC-COM-CONTROL",
    "DIAGNOSTIC-COMPONENT-NEEDS",
    "ATP-DEFINITION",
    "EXECUTION-ORDER-CONSTRAINT",
    "I-PDU-RECEIVED-BY-COM",
    "PROVIDED-SOMEIP-SERVICE-INSTANCE",
    "TRACE-SWITCH-ARTI",
    "LTS-13",
    "DIAGNOSTIC-SECURITY-LEVEL-INTERFACE",
    "WARMUP",
    "PERSISTENCY-REDUNDANCY-HANDLING-SCOPE-KEY",
    "VERSION-1",
    "STATE-CLIENT-INTERFACE",
    "DIAGNOSTIC-J-1939-NODE",
    "PORT-INTERFACE-MAPPING-SET",
    "REQUEST-CALLBACK-TYPE-SUPPLIER",
    "SHOW-TYPE",
    "ERROR-DETECTION",
    "PHM-SUPERVISED-ENTITY-INTERFACE",
    "PDUR-I-PDU-GROUP",
    "MO",
    "DEFINE-BY-IDENTIFIER",
    "150",
    "TIMING-DESCRIPTION",
    "DIAGNOSTIC-EVENT-TO-TROUBLE-CODE-J-1939-MAPPING",
    "LAST-MODE",
    "VARIABLE-DATA-PROTOTYPE-RECEIVED",
    "POSSIBLE-ERROR-REACTION",
    "DIAGNOSTIC-UPLOAD-INTERFACE",
    "SECURITY-CONNECTIVITY-ASSOCIATION",
    "DLT-APPLICATION-TO-PROCESS-MAPPING",
    "QUEUED-RECEIVER-COM-SPEC-PROPS",
    "AH",
    "LOWER-12-BIT",
    "APPLICATION-ASSOC-MAP-DATA-TYPE",
    "INDEPENDENT-VLAN-LEARNING",
    "AR--CLIENT--SERVER",
    "RESPOND-BEFORE-RESET",
    "UNNUMBER",
    "SYMBOL-PROPS",
    "SOVD-GATEWAY-DESIGN",
    "MEASURED-STACK-USAGE",
    "STATE-MANAGEMENT-TRIGGER-INTERFACE",
    "PROCESS-DESIGN",
    "SYNCHRONIZATION-TIMING-CONSTRAINT",
    "J-1939-TP-NODE",
    "FOR-ALL",
    "OBD-CONTROL-SERVICE-NEEDS",
    "ADAPTIVE-FIELD-SETTER-COMPLETED",
    "NOTHING",
    "ACL-OBJECT-SET",
    "GETTER-SETTER",
    "DDS-SECURE-COM-PROPS",
    "LIN-CLUSTER",
    "SOMEIP-SERVICE-INSTANCE-TO-MACHINE-MAPPING",
    "CAN-XL-PROPS",
    "LIN-COMMUNICATION-CONTROLLER",
    "USER-DEFINED-TRANSFORMATION-PROPS",
    "HR",
    "BSW-MODE-SWITCHED-ACK-EVENT",
    "OPERATION-CALL-RESPONSE-RECEIVED",
    "RPT-ENABLER-RAM-AND-ROM",
    "RESTART-APPLICATION",
    "NETWORK",
    "REST-ELEMENT-DEF",
    "SWITCH-FLOW-METERING-ENTRY",
    "KN",
    "GLOBAL-TIME-CAN-MASTER",
    "CRYPTO-MODULE-INSTANTIATION",
    "GA",
    "PROPRIETARY-2",
    "VO",
    "DLT-LOG-SINK-TO-PORT-PROTOTYPE-MAPPING",
    "NON-REENTRANT",
    "DIAGNOSTIC-RESPONSE-ON-EVENT-CLASS",
    "SO-AD-ROUTING-GROUP",
    "EVENT-WINDOW-CURRENT-AND-FOLLOWING-CYCLE",
    "DIAGNOSTIC-IUMPR-GROUP",
    "TLS-SECURE-COM-PROPS",
    "REFERENCE-TAILORING",
    "SYNCHRONIZED-SLAVE-TIME-BASE",
    "PLAIN",
    "ETHERNET-COMMUNICATION-CONTROLLER",
    "KEY-DERIVATION",
    "ABSTRACT-EXECUTION-CONTEXT",
    "DOCUMENTATION-CONTEXT",
    "POST-BUILD-VARIANT-CRITERION-VALUE-SET",
    "DYNAMIC",
    "DIAGNOSTIC-UPLOAD-DOWNLOAD-PORT-MAPPING",
    "AS",
    "CAT-1",
    "SAE-J-1939--73",
    "I-PV-6-EXT-HEADER-FILTER-SET",
    "GROSS",
    "NEW-IS-OUTSIDE",
    "BSW-EXTERNAL-TRIGGER-OCCURRED-EVENT",
    "ECUC-FLOAT-PARAM-DEF",
    "DIAGNOSTIC-READ-DATA-BY-IDENTIFIER-CLASS",
    "DIAGNOSTIC-MEMORY-ADDRESSABLE-RANGE-ACCESS",
    "UNIT-GROUP",
    "EVENT-WINDOW-INFINITE",
    "TT",
    "DETAILED",
    "25-24",
    "HI",
    "SOVD-SUB-COMPONENT-DESIGN",
    "SWC-MODE-MANAGER-ERROR-EVENT",
    "PERSISTENCY-FILE-PROXY",
    "SERVICE-INSTANCE-TO-SIGNAL-MAPPING",
    "NEW-IS-EQUAL",
    "SW-CLASS-INSTANCE",
    "NM-PDU",
    "CODEGENERATION",
    "OBJECT",
    "COMPLEX-DEVICE-DRIVER-SW-COMPONENT-TYPE",
    "RAW-DATA-STREAM-INTERFACE",
    "CRYPTO-TRUST-MASTER-INTERFACE",
    "STANDARD-PORT",
    "SOFTWARE-ACTIVATION-DEPENDENCY",
    "ROTATE-90-CCW-LIMIT-TO-TEXT",
    "TD-CP-SOFTWARE-CLUSTER-RESOURCE-MAPPING",
    "MODE-SWITCHED-ACK-EVENT",
    "CHECKPOINT-TRANSITION",
    "SECONDARY-ECU",
    "DEF-ITEM",
    "OR",
    "SDG-CAPTION",
    "NO-SUPERVISION",
    "HW-TYPE",
    "STATE-MANAGEMENT-REQUEST-TRIGGER",
    "TRIGGERED-ON-CHANGE-WITHOUT-REPETITION",
    "REPORTING-IN-CHRONLOGICAL-ORDER-OLDEST-FIRST",
    "DIAGNOSTIC-REQUEST-FILE-TRANSFER-INTERFACE",
    "SDG-PRIMITIVE-ATTRIBUTE",
    "PERSISTENCY-KEY-VALUE-DATABASE-INTERFACE",
    "NO-SHOW-CATEGORY",
    "SECURED-I-PDU",
    "INTEGER-32",
    "AUTO-IPDHCPV-4",
    "CLASSIC",
    "FM-FEATURE-MAP",
    "ETHERNET-MAC-RAW-DATA-STREAM-MAPPING",
    "SW-ADDR-METHOD",
    "CP-SOFTWARE-CLUSTER-TO-ECU-INSTANCE-MAPPING",
    "PROTECT-LAMP",
    "PERSISTENCY-FILE-PROXY-TO-FILE-MAPPING",
    "LN",
    "SECURITY-EVENT-CONTEXT-MAPPING-FUNCTIONAL-CLUSTER",
    "STRICT-PRIORITY",
    "GL",
    "CONFIDENTIALITY-OFFSET--0",
    "ROUGH-ESTIMATE-OF-EXECUTION-TIME",
    "NORMALFIXED",
    "SW-CLASS-ATTR-IMPL",
    "SDG-FOREIGN-REFERENCE",
    "ACL-PERMISSION",
    "DIAGNOSTIC-MULTIPLE-EVENT-INTERFACE",
    "FLOAT",
    "DIAGNOSTIC-IUMPR-TO-FUNCTION-IDENTIFIER-MAPPING",
    "RPT-EXECUTABLE-ENTITY",
    "FIELD",
    "BINARY-MANIFEST-ITEM-DEFINITION",
    "ISO-15031--6",
    "PROPULSION-SYSTEM-ACTIVE",
    "BY-SOURCE-TIMESTAMP",
    "TRIGGER-INTERFACE-MAPPING",
    "DIAGNOSTIC-ECU-INSTANCE-PROPS",
    "IMPLEMENTATION-DATA-TYPE-ELEMENT-EXTENSION",
    "RAW-DATA-STREAM-MAPPING",
    "FIRE-AND-FORGET-MAPPING",
    "SERVICE-INSTANCE-TO-MACHINE-MAPPING",
    "DIAGNOSTIC-INDICATOR-INTERFACE",
    "BRIEF-BYPASSING-FILTERS",
    "ROLL-BACK",
    "DIAGNOSTIC-SOVD-BULK-DATA",
    "ACCES-PERRMISSION-SERVICE-CLASS",
    "NOT-TESTED",
    "LIN-TP-CONFIG",
    "WARNING-INDICATOR-REQUESTED-BIT-NEEDS",
    "100BASE-TX",
    "TC",
    "PARAMETER-SW-COMPONENT-TYPE",
    "ABSTRACT-CAN-COMMUNICATION-CONTROLLER",
    "FM-FEATURE-SELECTION-SET",
    "J-1939-DCM-I-PDU",
    "ATP-FEATURE",
    "OPEN",
    "SOMEIP-TRANSFORMATION-PROPS",
    "DIAGNOSTIC-MEMORY-DESTINATION",
    "ARTIFACT-LOCATOR",
    "SYSTEM-TIMING",
    "HARDWARE-TEST-MANAGER",
    "ALLOCATOR",
    "DIAGNOSTIC-EVENT-TO-TROUBLE-CODE-UDS-MAPPING",
    "STATE-MANAGEMENT-STATE-MACHINE-ACTION-ITEM",
    "NO-CHECKPOINT-SUPERVISION",
    "J-19392",
    "ANY-SEND-OPERATION",
    "SYSTEM-SIGNAL",
    "FLEXRAY-TP-NODE",
    "APMC-CONTAINER-REFERENCE-VALUE",
    "BINARY-MANIFEST-RESOURCE-DEFINITION",
    "BRIEF",
    "SDG-PRIMITIVE-ATTRIBUTE-WITH-VARIATION",
    "TIME-SYNC-SERVER-CONFIGURATION",
    "UNDECIDED",
    "24-25",
    "CRYPTO-NEED-TO-CRYPTO-JOB-MAPPING",
    "DIAGNOSTIC-MAPPING",
    "DIAGNOSTIC-MEMORY-DESTINATION-PRIMARY",
    "DIAGNOSTIC-CONTROL-NEEDS",
    "10000BASE-T1",
    "STATE-MANAGEMENT-MODULE-INSTANTIATION",
    "DIAGNOSTIC-READ-SCALING-DATA-BY-IDENTIFIER",
    "CRYPTO-KEY-MANAGEMENT",
    "SW-AXIS-TYPE",
    "TRACE-SWITCH-NONE",
    "APMC-INSTANCE-REFERENCE-DEF",
    "CYCLE-REPETITION-5",
    "APMC-CHOICE-CONTAINER-DEF",
    "TH",
    "PSK",
    "DIAGNOSTIC-SOVD-PRIMITIVE-CONTENT-ELEMENT",
    "INT-16-BIT",
    "BINARY-MANIFEST-REQUIRE-RESOURCE",
    "ALWAYS-ENFORCE-TLS-CONNECTION",
    "ECUC-STRING-PARAM-DEF",
    "APMC-TEXTUAL-PARAM-VALUE",
    "SW-CODE-SYNTAX",
    "BSW-INTERNAL-BEHAVIOR",
    "INFINITE",
    "DIAGNOSTIC-ROUTINE-GENERIC-INTERFACE",
    "DIAGNOSTIC-CLEAR-CONDITION",
    "BUS-MIRROR-CHANNEL-MAPPING",
    "LOG-AND-TRACE-INTERFACE",
    "CONSISTENCY-NEEDS",
    "BG",
    "PASS-THROUGH-SW-CONNECTOR",
    "INOUT",
    "DIAGNOSTIC-EVENT-PORT-MAPPING",
    "DIAGNOSTIC-REQUEST-VEHICLE-INFO-CLASS",
    "MODE-ACCESS-POINT-IDENT",
    "ATP-BLUEPRINT",
    "LAND",
    "FIXED-SIZE",
    "DIAGNOSTIC-PROTOCOL",
    "REPORT-DTC-RECORD-INFORMATION-ON-DTC-STATUS-CHANGE",
    "SYNCHRONIZED",
    "ROOT-SW-CLUSTER-DESIGN-COMPONENT-PROTOTYPE",
    "INTERNAL-TRIGGER-OCCURRED-EVENT",
    "CRC-OPTIONAL",
    "CO",
    "CONCRETE-PATTERN-EVENT-TRIGGERING",
    "APMC-ABSTRACT-INSTANCE-REFERENCE-DEF",
    "INCREASING",
    "PRESHARED-KEY-IDENTITY",
    "DIAGNOSTIC-TROUBLE-CODE-OBD",
    "EXCLUDE-FROM-FLASH",
    "DIAGNOSTIC-STOP-ROUTINE",
    "CRC-NOT-VALIDATED",
    "DIAGNOSTIC-MONITOR-PORT-MAPPING",
    "CAN-SEC-CONNECTIVITY-ASSOCIATION",
    "RPT-CONTAINER",
    "MEASUREMENT-POINT",
    "TEST-FAILED-BIT",
    "HA",
    "PERIODIC-RATE-SLOW",
    "TLS-JOB-REQUIREMENT",
    "DATA-TRANSFORMATION",
    "ADAPTIVE-SERVICE-SUBSCRIPTION-COMPLETED",
    "DIAGNOSTIC-FREEZE-FRAME",
    "SWITCH-ATS-INSTANCE-ENTRY",
    "LIFE-CYCLE-STATE",
    "SW-COMPONENT-MAPPING-CONSTRAINTS",
    "HEAD",
    "DIAGNOSTIC-EVENT-INFO-NEEDS",
    "ES",
    "SHOW-SEE",
    "V-2-X-NOT-SUPPORTED",
    "BOLD",
    "SWITCH",
    "ECUC-QUERY-EXPRESSION",
    "DIAGNOSTIC-SESSION",
    "HEALTH-CHANNEL-EXTERNAL-MODE",
    "TRANSIENT-LOCAL",
    "TRANSFER",
    "OBD-DCY",
    "STRICT-MODE",
    "RTE-EVENT-IN-SYSTEM-SEPARATION",
    "EXPRESS",
    "48",
    "PREDEFINED-VARIANT",
    "DIAGNOSTIC-INDICATOR",
    "OFFSET-TIMING-CONSTRAINT",
    "DLT-USER-NEEDS",
    "SOMEIP-FIELD",
    "FULL-DUPLEX-MODE",
    "TRANSPORT",
    "TRANSIENT-FAULT",
    "PERSISTENCY-DEPLOYMENT-TO-DLT-LOG-CHANNEL-MAPPING",
    "PREEMPTABLE",
    "DIAGNOSTIC-SESSION-CONTROL-CLASS",
    "STOP-TRIGGER",
    "PERSISTENCY-DATA-ELEMENT",
    "IEEE-1722-RAW-DATA-STREAM-PRODUCER-INTERFACE",
    "RAW-DATA-STREAM-SERVER-INTERFACE",
    "RPT-COMPONENT",
    "SEC-OC-CRYPTO-SERVICE-MAPPING",
    "FAST-FLASHING-MODE",
    "DIAGNOSTIC-CLEAR-CONDITION-PORT-MAPPING",
    "SDG-FOREIGN-REFERENCE-WITH-VARIATION",
    "CLEAR",
    "COLLECTION",
    "FLEXRAY-TP-CONFIG",
    "IGNORE",
    "OVERWRITE",
    "J-19397",
    "ACL-ROLE",
    "DO-IP-NETWORK-CONFIGURATION-DESIGN",
    "DLT-LOG-SINK",
    "SW-INSTANCE",
    "TRACE-REFERRABLE",
    "NAND",
    "BACKGROUND-EVENT",
    "STATIC-SOCKET-CONNECTION",
    "SOVD-APP-DESIGN",
    "NEWLINE",
    "IDENT-CAPTION",
    "J-1939-SHARED-ADDRESS-CLUSTER",
    "LIMIT-TO-TEXT",
    "DIAGNOSTIC-EVENT-TO-OPERATION-CYCLE-MAPPING",
    "DIAGNOSTIC-ROUTINE-SUBFUNCTION",
    "DIAG-REQUEST",
    "PHYSICAL",
    "DIAGNOSTIC-SERVICE-SW-MAPPING",
    "AUTOSAR-DATA-TYPE",
    "V-2-X-FACILITIES",
    "PROVIDED-SERVICE-INSTANCE-TO-SW-CLUSTER-DESIGN-P-PORT-PROTOTYPE-MAPPING",
    "RPT-ENABLER-RAM",
    "NE",
    "WILL-RECEIVE",
    "CRYPTO-PROVIDER-TO-PORT-PROTOTYPE-MAPPING",
    "INFO",
    "ACTION",
    "DO-IP-FUNCTIONAL-CLUSTER-DESIGN",
    "SERVICE-INSTANCE-COLLECTION-SET",
    "STATE-MANAGEMENT-LEAVE-SUSPEND-TO-RAM-ACTION-ITEM",
    "IT",
    "DIAGNOSTIC-CONDITION",
    "DIAGNOSTIC-ABSTRACT-ALIAS-EVENT",
    "COM_AXIS",
    "MK",
    "WILL-SEND",
    "DIAGNOSTIC-EVENT",
    "CLIENT-ENCRYPT",
    "XCP",
    "RSA",
    "I-SIGNAL-PORT-TO-DIAGNOSTIC-EVENT-MAPPING",
    "ALIAS-NAME-SET",
    "INSTRUCTION",
    "DIAGNOSTIC-SERVICE-VALIDATION-MAPPING",
    "PLATFORM-MODULE-ETHERNET-ENDPOINT-CONFIGURATION",
    "DETERMINISTIC-SYNC-INSTANTIATION",
    "FLEXRAY-FRAME-TRIGGERING",
    "RX-TRIGGER",
    "SERVICE-PROXY-SW-COMPONENT-TYPE",
    "INHERITED-FROM-ARRAY-ELEMENT-TYPE-SIZE",
    "PASSTHROUGH",
    "OM",
    "DIAGNOSTIC-SOVD-CONTENT-GROUP",
    "IS-GREATER-THAN",
    "MANUAL-BY-TOPIC",
    "BSW-MODULE-ENTRY",
    "SCHEDULED",
    "C",
    "ATP-BLUEPRINTABLE",
    "BSW-BACKGROUND-EVENT",
    "DIAGNOSTIC-FIM-ALIAS-EVENT",
    "CRYPTO-CERTIFICATE",
    "SERVICE-INSTANCE-TO-SIGNAL-MAPPING-SET",
    "DIAGNOSTIC-SERVICE-GENERIC-MAPPING",
    "GRAYSCALE",
    "MAPPING-SCOPE-PARTITION",
    "REST-HTTP-PORT-PROTOTYPE-MAPPING",
    "ITU-BT-2020",
    "DETAILED-BYPASSING-FILTERS",
    "DIAGNOSTIC-ENABLE-CONDITION-PORT-MAPPING",
    "RAW-DATA-STREAM-DEPLOYMENT",
    "DIAGNOSTIC-SOVD-UPDATE-INTERFACE",
    "NON-VOLATILE",
    "BSW-ENTRY-RELATIONSHIP-SET",
    "LT-MESSAGE-COLLECTION-TO-PORT-PROTOTYPE-MAPPING",
    "TTCAN-COMMUNICATION-CONTROLLER",
    "END-TO-END-PROTECTION-SET",
    "CAUTION",
    "BUS-MIRROR-CHANNEL-MAPPING-FLEXRAY",
    "FM-FEATURE-RELATION",
    "SECRET-SEED",
    "PHM-LOGICAL-EXPRESSION",
    "SESSION-HANDLING-INACTIVE",
    "NONE",
    "TRANSFORMATION-I-SIGNAL-PROPS-IDENT",
    "TRIGGERED",
    "BURST-PATTERN-EVENT-TRIGGERING",
    "MODE-SWITCH-INTERFACE",
    "IDSM-MODULE-INSTANTIATION",
    "PROCESSING-STYLE-ASYNCHRONOUS-WITH-ERROR",
    "CRYPTO-SERVICE-MAPPING",
    "PERSISTENCY-DEPLOYMENT-TO-CRYPTO-KEY-SLOT-MAPPING",
    "BSW-MODULE-DEPENDENCY",
    "APMC-ABSTRACT-DEFINITION",
    "RESET-MCU",
    "AZ",
    "DIAGNOSTIC-MASTER-TO-SLAVE-EVENT-MAPPING-SET",
    "ADAPTIVE-APPLICATION-SW-COMPONENT-TYPE",
    "DIAGNOSTIC-EDR-SERVER-PORT-MAPPING",
    "CRYPTO-CERTIFICATE-TO-PORT-PROTOTYPE-MAPPING",
    "IS-LESS-OR-EQUAL",
    "CONTAINER-I-PDU",
    "SHOW-PAGE",
    "BINARY-MANIFEST-RESOURCE",
    "ABSTRACT-IAM-REMOTE-SUBJECT",
    "FAILURE-AND-SUCCESS",
    "SOVD-SERVER-INSTANTIATION",
    "IEEE-1722-TP-ACF-CONNECTION",
    "FIBEX-ELEMENT",
    "COM-GRANT",
    "GENERAL-PARAMETER",
    "CRYPTO-SERVICE-JOB-NEEDS",
    "APMC-FLOAT-PARAM-DEF",
    "SWC-INTERNAL-BEHAVIOR",
    "SRGB",
    "ETHERNET-RAW-DATA-STREAM-CLIENT-MAPPING",
    "CURVE-AXIS",
    "DDS-TOPIC-ACCESS-RULE",
    "UK",
    "LIN-SCHEDULE-TABLE",
    "LIN-MASTER",
    "DO-IP",
    "ENUMERATION-MAPPING-TABLE",
    "BINARY-MANIFEST-ITEM",
    "BREAK",
    "V-2-X-MANAGEMENT",
    "ADAPTIVE-SERVICE-OFFER-COMPLETED",
    "DIAGNOSTIC-SOVD-CONTENT-INTERFACE",
    "STATE-MANAGEMENT-EM-ERROR-INTERFACE",
    "DIAGNOSTIC-SERVICE-INSTANCE",
    "APPLICATION",
    "TO",
    "HW-ATTRIBUTE-DEF",
    "FRAME-ETHERNET-QUEUED-FOR-TRANSMISSION",
    "INSTALL",
    "TD-CP-SOFTWARE-CLUSTER-MAPPING-SET",
    "LIN-NM-CLUSTER",
    "USER-DEFINED-EVENT-DEPLOYMENT",
    "ECU-PARTITION",
    "SHORT-HEADER",
    "RECT",
    "DIAGNOSTIC-EXTERNAL-AUTHENTICATION-PORT-MAPPING",
    "STATE-MANAGEMENT-REQUEST-ERROR",
    "PROCESS-TO-MACHINE-MAPPING",
    "CLIENT-SERVER-OPERATION",
    "SINGLE-LANGUAGE-REFERRABLE",
    "NOT",
    "DIAGNOSTIC-SERVICE-VALIDATION-INTERFACE",
    "DIAGNOSTIC-EXTENDED-DATA-RECORD-NEEDS",
    "REPLACE-BY-TIMEOUT-SUBSTITUTION-VALUE",
    "DERIVED-FROM",
    "PS",
    "IEEE-1722-TP-AV-CONNECTION",
    "COM-MANAGEMENT-MAPPING",
    "SEC-OC-SECURE-COM-PROPS",
    "REST-SERVICE-INTERFACE",
    "FULL",
    "VEHICLE-PACKAGE",
    "I-SIGNAL-TO-I-PDU-MAPPING",
    "DEFAULT-IF-REVISION-UPDATE",
    "OBSERVER",
    "TD-EVENT-SERVICE-INSTANCE-FIELD",
    "REST-PRIMITIVE-PROPERTY-DEF",
    "TLS-CRYPTO-CIPHER-SUITE-PROPS",
    "CRYPTO-KEY-SLOT-DESIGN",
    "DELETE-OLDEST",
    "BN",
    "I-SIGNAL",
    "EU",
    "BSW-MODULE-CALL-POINT",
    "DIAGNOSTIC-J-1939-SPN-MAPPING",
    "DIAGNOSTIC-UPLOAD-DOWNLOAD-NEEDS",
    "BSW-MODE-SWITCH-EVENT",
    "COMPLEXEVENT",
    "PDF",
    "ECUC-VALIDATION-CONDITION",
    "ABSTRACT-CAN-PHYSICAL-CHANNEL",
    "J-1939-NM--SCA",
    "DIAGNOSTIC-SOVD-CONFIGURATION-DATA-IDENTIFIER-MAPPING",
    "REST-ENDPOINT-PUT",
    "ADDR-METHOD-SHORT-NAME",
    "REQUIRED-DDS-SERVICE-INSTANCE",
    "RTE-EVENT-IN-COMPOSITION-TO-OS-TASK-PROXY-MAPPING",
    "DEFAULT-TRIGGER",
    "ROUGH-ESTIMATE-HEAP-USAGE",
    "SEARCH-FOR-ID",
    "AUTONOMOUS",
    "ENCRYPT-AND-SIGN-WITH-ORIGIN-AUTHENTICATION",
    "PHYSICAL-CHANNEL",
    "ON-CHANGE-OF-DATA-IDENTIFIER",
    "DDS-CP-QOS-PROFILE",
    "VERIFY",
    "VARIANT-PRE-COMPILE",
    "SECURITY-EVENT-CONTEXT-MAPPING-APPLICATION",
    "APMC-PARAMETER-VALUE",
    "COUPLING-PORT-FIFO",
    "PHM-RULE",
    "FLEXRAY-TP-PDU-POOL",
    "RECOVERY-VIA-APPLICATION-ACTION-TO-CLIENT-SERVER-OPERATION-MAPPING",
    "IEEE-1722-TP-ACF-LIN",
    "KEYWORD-SET",
    "AP-APPLICATION-ERROR",
    "DIAGNOSTIC-J-1939-FREEZE-FRAME",
    "APMC-CONFIGURATION-ELEMENT-DEF",
    "REST-ENDPOINT-POST",
    "SIGNAL-BASED-FIELD-DEPLOYMENT",
    "ACTIVATION-AND-TRIGGER-UNICAST",
    "DIAGNOSTIC-DATA-TRANSFER-CLASS",
    "DIAGNOSTIC-SW-MAPPING",
    "DIAGNOSTIC-EVENT-MANAGER-NEEDS",
    "SERVICE-ONLY",
    "DO-IP-LOGICAL-ADDRESS",
    "ADAPTIVE-METHOD-RESPONSE-RECEIVED",
    "SUPPORTS-BUFFER-LOCKING",
    "UP-LINK-PORT",
    "FLEXRAY-FRAME",
    "KEEP-AND-FAIL",
    "SOMEIP-SD-SERVER-SERVICE-INSTANCE-CONFIG",
    "BSW-VARIABLE-ACCESS",
    "SQ",
    "DIAGNOSTIC-SECURITY-ACCESS",
    "RESET-ECU",
    "WAIT-FOR-VEHICLE-SAFE-STATE",
    "REST-ENDPOINT-DELETE",
    "USE-ARGUMENT-TYPE",
    "IEEE-1722-TP-IIDC-CONNECTION",
    "CAPTURE-ASYNCHRONOUS-TO-REPORTING",
    "RECOMMENDED-CONFIGURATION",
    "RECOVERY-NOTIFICATION-TO-P-PORT-PROTOTYPE-MAPPING",
    "FRAME",
    "HW-ELEMENT",
    "DIAGNOSTIC-TROUBLE-CODE-J-1939",
    "DIAGNOSTIC-OPERATION-CYCLE-PORT-MAPPING",
    "TRANSFORMER-HARD-ERROR-EVENT",
    "DIAGNOSTIC-CUSTOM-SERVICE-CLASS",
    "IMPLEMENTATION-DATA-TYPE",
    "STRICTLY-INCREASING",
    "PERSISTENCY-PORT-PROTOTYPE-TO-FILE-STORAGE-MAPPING",
    "OS-TASK-EXECUTION-EVENT",
    "EVENT-MAPPING",
    "FIX_AXIS",
    "DOCUMENT-ELEMENT-SCOPE",
    "IMPLEMENTATION-DATA-TYPE-EXTENSION",
    "DIAGNOSTIC-SOVD-CONFIGURATION",
    "SOMEIP-REMOTE-UNICAST-CONFIG",
    "100BASE-T1",
    "ABSTRACT-SUSPEND-TO-RAM-INTERFACE",
    "DIAGNOSTIC-REQUEST-FILE-TRANSFER",
    "ECUC-FOREIGN-REFERENCE-DEF",
    "SUSPEND-TO-RAM-HUB-INTERFACE",
    "CAPTURE-ASYNCHRONOUSLY-TO-REPORTING",
    "IEEE-1722-TP-ETHERNET-FRAME",
    "PHYSICAL-CAN-FD",
    "44-1-KHZ",
    "ADAPTIVE-FIELD-NOTIFICATION-SENT",
    "TD-EVENT-SWC-INTERNAL-BEHAVIOR",
    "DIAGNOSTIC-SOVD-LOG",
    "TIME-MASTER",
    "SECURITY-EVENT-REPORT-INSTANCE-VALUE",
    "APMC-CONTAINER-ELEMENT-VALUE",
    "YO",
    "GENERIC-DIAGNOSTIC-TRANSPORT-INSTANTIATION",
    "TIMING-CLOCK",
    "BAYER-RGGB",
    "MACHINE-CYCLE",
    "INTEGER-64",
    "SOVD-ABSTRACT-CONTRIBUTING-ENTITY",
    "DIAGNOSTIC-DO-IP-ENTITY-IDENTIFICATION-INTERFACE",
    "FUNCTION-GROUP-SET",
    "EQUAL",
    "AGE-CONSTRAINT",
    "TRACE-SWITCH-ARTI-AND-LOG",
    "RECOVERY-NOTIFICATION",
    "APMC-FOREIGN-REFERENCE-VALUE",
    "ATP-PROTOTYPE",
    "MIXED",
    "DIAGNOSTIC-SOVD-METHOD-PRIMITIVE",
    "END-TO-END-PROTECTION",
    "EXECUTION-TIME",
    "APMC-URI-FOREIGN-REFERENCE-DEF",
    "STATE-MANAGEMENT-ENTER-SUSPEND-TO-RAM-OS-ACTION-ITEM",
    "PARAMETER-INTERFACE",
    "VARIABLE-AND-PARAMETER-INTERFACE-MAPPING",
    "SOMEIP-PROVIDED-EVENT-GROUP",
    "STATE-DEPENDENT-FIREWALL",
    "REST-ABSTRACT-PROPERTY-DEF",
    "APPLICATION-ERROR",
    "GLOBAL-TIME-CAN-SLAVE",
    "TTCAN-CLUSTER",
    "SIMULATED-EXECUTION-TIME",
    "SERVER-AUTHENTICATE",
    "ECU-STATE-MGR-USER-NEEDS",
    "SOCKET-ADDRESS",
    "J-1939-CLUSTER",
    "DIAGNOSTIC-SOVD-PORT-INTERFACE",
    "DIAGNOSTIC-ENVIRONMENTAL-CONDITION",
    "BINARY-MANIFEST-ADDRESSABLE-OBJECT",
    "ADAPTIVE-SWC-INTERNAL-BEHAVIOR",
    "BSW-INTERRUPT-ENTITY",
    "DIAGNOSTIC-POWERTRAIN-FREEZE-FRAME",
    "DIAGNOSTIC-ECU-RESET",
    "IP-SEC-RULE",
    "GENERAL-PURPOSE-PDU",
    "PROVIDED-DDS-SERVICE-INSTANCE",
    "SERVICE-INTERFACE-APPLICATION-ERROR-MAPPING",
    "ECU-INSTANCE",
    "CP-SW-CLUSTER-TO-DIAG-ROUTINE-SUBFUNCTION-MAPPING",
    "HEALTH-CHANNEL-SUPERVISION",
    "PER-INSTANCE-MEMORY",
    "DEFAULT",
    "DIAGNOSTIC-MEMORY-BY-ADDRESS",
    "ENHANCED",
    "CRYPTO-CERTIFICATE-GROUP-TO-PORT-PROTOTYPE-MAPPING",
    "UPDATE-CONFIGURATION",
    "NL",
    "TARGET-CONTAINER",
    "NETWORK-HANDLE-PORT-MAPPING",
    "CP-SOFTWARE-CLUSTER-SERVICE-RESOURCE",
    "DHCPV-6",
    "PERSISTENCY-FILE-ELEMENT",
    "REPORTING-IN-CHRONOLOGICAL-ORDER-OLDEST-FIRST",
    "SYNCHRONOUS",
    "DDS-METHOD-DEPLOYMENT",
    "DIAGNOSTIC-WRITE-DATA-BY-IDENTIFIER-CLASS",
    "CPP-IMPLEMENTATION-DATA-TYPE-CONTEXT-TARGET",
    "AFTERMAKET",
    "DATA-TYPE-MAPPING-SET",
    "DIAGNOSTIC-DYNAMICALLY-DEFINE-DATA-IDENTIFIER-CLASS",
    "CYCLE-REPETITION-2",
    "LINK-LOCAL--DOIP",
    "ENCRYPT-AND-SIGN",
    "APMC-STRONG-REVISION-LABEL-PARAM-DEF",
    "DDS-EVENT-DEPLOYMENT",
    "OUT",
    "HEAP-USAGE",
    "MEDIUM",
    "CIRCLE",
    "CRYPTO-KEY-SLOT-CLIENT-INTERFACE",
    "ASYNCHRONOUS-SERVER-CALL-RETURNS-EVENT",
    "STD",
    "IP-IAM-REMOTE-SUBJECT",
    "EXCLUSIVE-AREA",
    "MIDDLE",
    "IEEE-1722-TP-CONNECTION",
    "MEASURED-HEAP-USAGE",
    "DO-IP-LOGIC-ADDRESS",
    "RUNNABLE-ENTITY-TERMINATED",
    "ZH",
    "RPT-ENABLER-ROM",
    "REDUNDANT",
    "USER-DEFINED-GLOBAL-TIME-SLAVE",
    "IA",
    "APMC-IP-V4-ADDRESS-PARAM-DEF",
    "DIAGNOSTIC-SOVD-AUTHORIZATION-INTERFACE",
    "DIAGNOSTIC-ENABLE-CONDITION-GROUP",
    "DIAGNOSTIC-DATA-BY-IDENTIFIER",
    "FUNCTION-INHIBITION-MANAGER",
    "IEC-61937",
    "I-PDU-PORT",
    "DELEGATION-SW-CONNECTOR",
    "ACCESS-PERMISSION-SERVICE-INSTANCE",
    "UPLOADABLE-DESIGN-ELEMENT",
    "USER-DEFINED-I-PDU",
    "GN",
    "IDSM-TRAFFIC-LIMITATION",
    "DIAGNOSTIC-CONTROL-DTC-SETTING",
    "BSW",
    "VIDEO-FRAME",
    "SERVICE-INTERFACE-METHOD-MAPPING",
    "SILENT",
    "WAIT-TIME-DATE",
    "DO-IP-ACTIVATION-LINE-NEEDS",
    "NO-BOOT",
    "J-1939-NODE",
    "FIELD-MAPPING",
    "DIAG-EVENT-DEBOUNCE-TIME-BASED",
    "TD-EVENT-VFB",
    "SECTION-NAME-PREFIX",
    "I-PV-6-EXT-HEADER-FILTER-LIST",
    "BUS-MIRROR-CHANNEL-MAPPING-CAN",
    "APMC-FUNCTIONAL-CLUSTER-DEF",
    "FLEXRAY-AR-TP-NODE",
    "DATA-RECEIVED-EVENT",
    "CAN-NM-NODE",
    "PHM-CONTRIBUTION-TO-MACHINE-MAPPING",
    "OC",
    "PERSISTENCY-FILE",
    "LOGICAL-AND",
    "SERVICE-INTERFACE-DEPLOYMENT-ELEMENT",
    "COM-CERTIFICATE-TO-CRYPTO-CERTIFICATE-MAPPING",
    "DIAGNOSTIC-REQUEST-EMISSION-RELATED-DTC-PERMANENT-STATUS",
    "TD-EVENT-MODE-DECLARATION",
    "PHYSICAL-DIMENSION",
    "DIAGNOSTIC-DEBOUNCE-ALGORITHM-PROPS",
    "TOPIC-PREFIX",
    "I-SIGNAL-I-PDU",
    "ASYNCHRONOUS-SERVER-CALL-RESULT-POINT",
    "APPLICABILITY-INFO-SET",
    "FIREWALL-STATE-SWITCH-INTERFACE",
    "TD-EVENT-VFB-PORT",
    "FA",
    "ABSTRACT-DO-IP-PORT-MAPPING",
    "ASYNCHRONOUS-SERVER-CALL-POINT",
    "IEEE-1722-RAW-DATA-STREAM-MAPPING",
    "VIDEO-LINE",
    "DIAGNOSTIC-SOFTWARE-CLUSTER-PROPS",
    "PERSISTENCY-INTERFACE",
    "SW-BASE-TYPE",
    "RU",
    "PROCESSING-STYLE-ASYNCHRONOUS",
    "NO-MONOTONY",
    "SYSTEM-SIGNAL-GROUP-TO-COMMUNICATION-RESOURCE-MAPPING",
    "HW-PIN-GROUP",
    "DDS-CP-DOMAIN",
    "KEEP-ALL",
    "MODE-DECLARATION-MAPPING",
    "AGGREGATION-TAILORING",
    "DIAGNOSTIC-SERVICE-DATA-MAPPING",
    "DDS-FIELD-DEPLOYMENT",
    "APMC-FOREIGN-REFERENCE-DEF",
    "SIGN-WITH-ORIGIN-AUTHENTICATION",
    "IDS-FUNCTIONAL-CLUSTER-DESIGN",
    "DIAGNOSTIC-AUTHENTICATION-CLASS",
    "DIAGNOSTIC-SERVICE-TABLE",
    "COMPU-METHOD",
    "SLP",
    "BSW-DEBUG-INFO",
    "SERVICE-INTERFACE-PEDIGREE",
    "TEST-FAILED",
    "FIRST-TO-SECOND",
    "XYZ",
    "SYNCHRONIZED-TIME-BASE-PROVIDER-INTERFACE",
    "MN",
    "SOMEIP",
    "CAPTURE-SYNCHRONOUS-TO-REPORTING",
    "TRANSFORMER-STATUS-FORWARDING",
    "DIAGNOSTIC-TRANSFER-EXIT-CLASS",
    "DIAGNOSTIC-VERIFY-CERTIFICATE-BIDIRECTIONAL",
    "OBSERVER-BASED",
    "DDS-CP-TOPIC",
    "USER-DEFINED-SERVICE-INTERFACE-DEPLOYMENT",
    "J-1939-CONTROLLER-APPLICATION",
    "DEFICIT-ROUND-ROBIN",
    "OEM-BOOT",
    "RUST",
    "J-1939",
    "NO-SHOW-ALIAS-NAME",
    "DATA-INTERFACE",
    "OPAQUE",
    "CRC-VALIDATED",
    "SIGNAL-BASED-EVENT-DEPLOYMENT",
    "PUT",
    "72",
    "NUMBER",
    "APMC-CHOICE-CONTAINER-REFERENCE-DEF",
    "TRANSFORMER-ERROR-HANDLING",
    "TIME-BASE-PROVIDER-TO-PERSISTENCY-MAPPING",
    "CAN-BE-REMOVED",
    "DO-IP-SERVICE-NEEDS",
    "FR",
    "IAM-MODULE-INSTANTIATION",
    "DROP-UNTAGGED",
    "VARIANT-POST-BUILD-LOADABLE",
    "OBD-MONITOR-SERVICE-NEEDS",
    "12",
    "BUS-MIRROR-CHANNEL-MAPPING-USER-DEFINED",
    "RESPONSE",
    "COM-SEC-OC-TO-CRYPTO-KEY-SLOT-MAPPING",
    "STD-CPP-IMPLEMENTATION-DATA-TYPE",
    "COUPLING-PORT-SHAPER",
    "NO-SHOW-NUMBER",
    "SUPERVISION-MODE-CONDITION",
    "BLOCK-STATE",
    "DIAGNOSTIC-EXTENDED-DATA-RECORD-CLIENT-PORT-MAPPING",
    "REQUIRED-USER-DEFINED-SERVICE-INSTANCE",
    "DIAGNOSTIC-SOVD-CONTENT-ELEMENT-INTERFACE",
    "ECUC-PARAMETER-DEF",
    "NEW-IS-LESS",
    "NO-TRANSFORMER-ERROR-HANDLING",
    "LOCAL",
    "DIAGNOSTIC-SOVD-CONFIGURATION-PARAMETER",
    "TRACEABLE-TABLE",
    "REST-ENDPOINT-GET",
    "200",
    "API-USE",
    "DEFAULT-TRACE-STATE-ENABLED",
    "EXECUTE",
    "RTE-EVENT-IN-COMPOSITION-SEPARATION",
    "DIAGNOSTIC-WRITE-MEMORY-BY-ADDRESS-CLASS",
    "CRYPTO-KEY-SLOT-TO-PORT-PROTOTYPE-MAPPING",
    "ARBITRATION",
    "ARTIFACT-CHECKSUM-TO-CRYPTO-PROVIDER-MAPPING",
    "STATE-MANAGEMENT-FUNCTION-GROUP-SWITCH-NOTIFICATION-INTERFACE",
    "REF-ALL",
    "EXECUTABLE-ENTITY-ACTIVATION-REASON",
    "TRANSFORMATION-TECHNOLOGY",
    "SWC-TO-APPLICATION-PARTITION-MAPPING",
    "SIGNAL-SERVICE-TRANSLATION-PROPS",
    "TD-EVENT-SWC-INTERNAL-BEHAVIOR-REFERENCE",
    "DIAGNOSTIC-TROUBLE-CODE-PROPS",
    "TRIGGERED-ON-EVALUATION",
    "FIRST-CONTAINED-TRIGGER",
    "ESP",
    "DIAGNOSTIC-GENERIC-UDS-INTERFACE",
    "CONST",
    "RO",
    "POSIX-USER",
    "SW-MC-INTERFACE",
    "SHARED-VLAN-LEARNING",
    "STANDARD",
    "CP-SOFTWARE-CLUSTER-RESOURCE-TO-APPLICATION-PARTITION-MAPPING",
    "192-KHZ",
    "SWITCH-ASYNCHRONOUS-TRAFFIC-SHAPER-GROUP-ENTRY",
    "CLIENT-ID-DEFINITION",
    "DERIVED-FROM-DESIGN",
    "CRYPTO-KEY-SLOT-USER-DESIGN-MAPPING",
    "PORT-INTERFACE",
    "88-2-KHZ",
    "BUILD-ACTION-ENTITY",
    "GZIP",
    "PROCESS-IS-SELF-TERMINATING",
    "DIAGNOSTIC-EDR-SENDER-PORT-MAPPING",
    "CRC-IGNORED",
    "BEST-EFFORT",
    "SIGNAL-SERVICE-TRANSLATION-ELEMENT-PROPS",
    "DHCPV-4",
    "HEALTH-CHANNEL-EXTERNAL-STATUS",
    "TX-TRIGGER-SINGLE",
    "CRC-NOT-SUPPORTED",
    "SEC-OC-DEPLOYMENT",
    "TLS-JOB-MAPPING",
    "HEALTH-CHANNEL",
    "SLAVE-PASSIVE",
    "SWITCH-STREAM-GATE-ENTRY",
    "VARIANT-POST-BUILD-SELECTABLE",
    "DO-IP-LOGIC-TARGET-ADDRESS-PROPS",
    "CHANNEL-A",
    "LIMIT",
    "MASKED-NEW-DIFFERS-MASKED-OLD",
    "DIAGNOSTIC-CAPABILITY-ELEMENT",
    "RAW",
    "J-1922",
    "POWER",
    "ECUC-BOOLEAN-PARAM-DEF",
    "ETHERNET-PHYSICAL-CHANNEL",
    "SENT-TAGGED",
    "IK",
    "TRANSFORMATION-PROPS-TO-SERVICE-INTERFACE-MAPPING-SET",
    "SHOW-CATEGORY",
    "ECUC-LINKER-SYMBOL-DEF",
    "TE",
    "DIAGNOSTIC-REQUEST-UPLOAD-CLASS",
    "DATA-PROTOTYPE-TRANSFORMATION-PROPS-IDENT",
    "DOMAIN-PARTICIPANT-USER-DATA-QOS",
    "SOFTWARE-PACKAGE",
    "TIMING-EXTENSION-RESOURCE",
    "LOG-AND-TRACE-MESSAGE-COLLECTION-SET",
    "I-SIGNAL-GROUP",
    "REPORT",
    "CRYPTO-KEY-SLOT-USER-DESIGN",
    "DLT-ARGUMENT-PROPS",
    "PSK-IDENTITY-TO-KEY-SLOT-MAPPING",
    "CRYPTO-DRIVER",
    "OS-MODULE-INSTANTIATION",
    "DIAGNOSTIC-REQUEST-CURRENT-POWERTRAIN-DATA-CLASS",
    "CP-SOFTWARE-CLUSTER-BINARY-MANIFEST-DESCRIPTOR",
    "DIAGNOSTIC-CLEAR-CONDITION-NEEDS",
    "MAPPING-SCOPE-ECU",
    "CA",
    "BOLDITALIC",
    "FLAT-MAP",
    "SERVICE-METHOD-DEPLOYMENT",
    "ICV-IGNORED",
    "COUPLING-PORT-SCHEDULER",
    "PORT-INTERFACE-TO-DATA-TYPE-MAPPING",
    "ROUGH-ESTIMATE-STACK-USAGE",
    "CONDITIONAL",
    "1-0",
    "GIF",
    "RED-STOP-LAMP",
    "DIAGNOSTIC-REQUEST-ON-BOARD-MONITORING-TEST-RESULTS-CLASS",
    "DOCUMENTATION",
    "CLASS-CONTENT-CONDITIONAL",
    "DEBUG",
    "ECUC-REFERENCE-DEF",
    "DIAGNOSTIC-SOVD-PROXIMITY-CHALLENGE-INTERFACE",
    "SW-CALPRM-PROTOTYPE",
    "DDS-SIGNAL",
    "COMMUNICATION-INTER-ECU",
    "SERVICE-INSTANCE-TO-SW-CLUSTER-DESIGN-PORT-PROTOTYPE-MAPPING",
    "ABSTRACT-DO-IP-LOGIC-ADDRESS-PROPS",
    "ON-EXIT",
    "ECUC-COMMON-ATTRIBUTES",
    "CLIENT-DECRYPT",
    "COMMAND-LINE-SHORT-FORM",
    "REST-OBJECT-REF",
    "PROCESSOR-CORE",
    "SW-CLASS-PROTOTYPE",
    "SWC",
    "AFTER-SALES",
    "SYMMETRIC",
    "CAN-FRAME",
    "CONTINUE-AT-IT-POSITION",
    "NO-SHOW-LONG-NAME",
    "CALIBRATION-OFFLINE",
    "CRYPTO-PROVIDER",
    "TIFF",
    "SCHEDULE-VARIANT-5",
    "PERSISTENCY-KEY-VALUE-DATABASE",
    "SPORADIC-EVENT-TRIGGERING",
    "CYCLE-REPETITION-20",
    "8-KHZ",
    "SCHEDULE-VARIANT-2",
    "SW-COMPONENT-PROTOTYPE",
    "DIAGNOSTIC-PARAMETER-IDENT",
    "ENCRYPTION",
    "CALLBACK",
    "CODE-GENERATION-TIME",
    "MS",
    "30",
    "PERSISTENCY-REDUNDANCY-HANDLING-SCOPE-STORAGE",
    "ETHERNET-WAKEUP-SLEEP-ON-DATALINE-CONFIG",
    "BT-REC-601",
    "ECU-MANAGER",
    "REJECT",
    "DIAGNOSTIC-AUTHENTICATION",
    "FIX-AXIS",
    "PARTIAL-NETWORK",
    "DIAGNOSTIC-DATA-IDENTIFIER-GENERIC-INTERFACE",
    "REST-BOOLEAN-PROPERTY-DEF",
    "TD-EVENT-BSW",
    "BSW-DATA-RECEIVED-EVENT",
    "ECUC-ADD-INFO-PARAM-DEF",
    "ECUC-DESTINATION-URI-DEF",
    "MANUAL-BY-PARTICIPANT",
    "EXECUTABLE",
    "STATE-MANAGEMENT-SUSPEND-TO-RAM-ACTION-ITEM",
    "LONG-HEADER",
    "USER-DEFINED-METHOD-DEPLOYMENT",
    "SW",
    "DIAGNOSTIC-REQUEST-CURRENT-POWERTRAIN-DATA",
    "NO-STATUS-BYTE-CHANGE",
    "MT",
    "VARIABLE-DATA-PROTOTYPE",
    "HW-ATTRIBUTE-LITERAL-DEF",
    "TLS-12",
    "VARIATION-POINT-PROXY",
    "CPP-IMPLEMENTATION-DATA-TYPE-ELEMENT",
    "DIAGNOSTIC-RESPONSE-ON-EVENT",
    "DIAGNOSTIC-SOVD-SERVICE-VALIDATION-PORT-MAPPING",
    "MG",
    "ABSTRACT-SUSPEND-TO-RAM-MAPPING",
    "TD-EVENT-OPERATION",
    "APPLICATION-COMPOSITE-ELEMENT-DATA-PROTOTYPE",
    "PORT-BLUEPRINT",
    "APPLICATION-PARTITION",
    "PR-PORT-PROTOTYPE",
    "UDP-NM",
    "CLEAR-DYNAMICALLY-DEFINE-DATA-IDENTIFIER",
    "IS-NOT-EQUAL",
    "SERVICE-DISCOVERY",
    "RETURN-VALUE-PROVIDED",
    "IMPOSITION-TIME",
    "TRACEABLE",
    "R-4--2",
    "QU",
    "SERVICE-INSTANCE-TO-PORT-PROTOTYPE-MAPPING",
    "SW-RECORD-LAYOUT",
    "CRYPTO-KEY-SLOT-USAGE-DESIGN-MAPPING",
    "SOMEIP-TP-CHANNEL",
    "WARN",
    "FRAME-QUEUED-FOR-TRANSMISSION",
    "ROTATE-90-CW-FIT-TO-TEXT",
    "VIEW-MAP",
    "SOCKET-CONNECTION-IPDU-IDENTIFIER-SET",
    "DIAGNOSTIC-WRITE-DATA-BY-IDENTIFIER",
    "KEEP",
    "APMC-CONTAINER-DEF",
    "DIAGNOSTIC-ECU-RESET-INTERFACE",
    "RECOVERY-VIA-APPLICATION-ACTION",
    "BSW-IMPLEMENTATION",
    "CALLOUT",
    "BSW-MODULE-ENTITY",
    "PLATFORM-MODULE-ENDPOINT-CONFIGURATION",
    "UCM-TO-TIME-BASE-RESOURCE-MAPPING",
    "CONSISTENCY-NEEDS-BLUEPRINT-SET",
    "NODE",
    "NO-SUPPORT",
    "PROTECTED",
    "DIAGNOSTIC-AUTH-TRANSMIT-CERTIFICATE-EVALUATION",
    "OFFSET",
    "STARTUP-CONFIG",
    "TL",
    "ADAPTIVE-METHOD-CALLED",
    "PERSISTENCY-DEPLOYMENT-ELEMENT-TO-CRYPTO-KEY-SLOT-MAPPING",
    "ISO-6",
    "DIAGNOSTIC-SOVD-OPERATION",
    "DA",
    "SW-CONNECTOR",
    "CRYPTO-CERTIFICATE-GROUP",
    "FLEXRAY-TP-CONNECTION-CONTROL",
    "IDSM-REPORTING-MODE-PROVIDER-INTERFACE",
    "TRANSFORMATION-PROPS-SET",
    "PTP--IEEE-1588--2002",
    "NM-ECU",
    "ONLY-THIS-CYCLE-AND-READINESS",
    "CRYPTO-PRIMITIVE",
    "preserve",
    "ZU",
    "MAC-SEC-GLOBAL-KAY-PROPS",
    "COUPLING-PORT-ABSTRACT-SHAPER",
    "IDS-MGR-CUSTOM-TIMESTAMP-NEEDS",
    "DIAGNOSTIC-SESSION-CONTROL",
    "FY",
    "ADAPTIVE-EVENT-SENT",
    "FINISH",
    "SWITCH-STREAM-FILTER-ACTION-DEST-PORT-MODIFICATION",
    "NO-SHOW-SEE",
    "ROUTER",
    "STEADY",
    "USER-DEFINED-COMMUNICATION-CONTROLLER",
    "SIGNAL-BASED-FIELD-TO-I-SIGNAL-TRIGGERING-MAPPING",
    "COM-OFFER-SERVICE-GRANT-DESIGN",
    "SOCKET-CONNECTION-BUNDLE",
    "GD",
    "DETERMINISTIC-SYNC-MASTER-TO-TIME-BASE-CONSUMER-MAPPING",
    "INTERRUPT",
    "SIGNAL-BASED-METHOD-TO-I-SIGNAL-TRIGGERING-MAPPING",
    "SD",
    "ETHERNET-FRAME-TRIGGERING",
    "BUILD-ACTION-MANIFEST",
    "APPLICATION-PARTITION-TO-ECU-PARTITION-MAPPING",
    "GLOBAL-TIME-GATEWAY",
    "ABSTRACT-CAN-CLUSTER",
    "SECURITY-EVENT-ONE-EVERY-N-FILTER",
    "DIAGNOSTIC-TRANSFER-EXIT",
    "DIAGNOSTIC-FIM-ALIAS-EVENT-GROUP",
    "SERVICE-INTERFACE-ELEMENT-SECURE-COM-CONFIG",
    "DIAGNOSTIC-STORAGE-CONDITION-NEEDS",
    "TA",
    "DLT-LOG-CHANNEL",
    "DIAGNOSTIC-CONTROL-DTC-SETTING-CLASS",
    "TEST-PASSED",
    "CRYPTO-NEED-TO-PORT-PROTOTYPE-MAPPING",
    "SIGNAL-SERVICE-TRANSLATION-PROPS-SET",
    "PT",
    "EXCLUSIVE",
    "ATOMIC-SW-COMPONENT-TYPE",
    "OPERATING-SYSTEM",
    "FUNCTIONAL-CLUSTER-TO-SECURITY-EVENT-DEFINITION-MAPPING",
    "UPLOADABLE-DEPLOYMENT-ELEMENT",
    "ADAPTIVE-SERVICE-STOP-SUBSCRIPTION-STARTED",
    "DIAGNOSTIC-COM-CONTROL-CLASS",
    "SOVD-FUNCTIONAL-CLUSTER-DESIGN",
    "DIAGNOSTIC-DYNAMICALLY-DEFINE-DATA-IDENTIFIER",
    "TW",
    "CRC-SUPPORTED",
    "CONSOLE",
    "ABSTRACT-SYNCHRONIZED-TIME-BASE-INTERFACE",
    "WEIGHTED-ROUND-ROBIN",
    "USER-DEFINED-GLOBAL-TIME-MASTER",
    "WATCH-DOG-MANAGER",
    "PROCESS-PHM-ACTION-ITEM",
    "J-1939-DCM",
    "IEEE-1722-TP-AAF-CONNECTION",
    "TRANSIENT",
    "TD-EVENT-SLLET",
    "DDS-SERVICE-INSTANCE-FIELD-CP",
    "CSERS",
    "BSW-DIRECT-CALL-POINT",
    "SOMEIP-METHOD",
    "SL",
    "SW-SYSTEMCONST",
    "SG",
    "PAYLOAD-AS-POINTER-TO-ARRAY",
    "DIAGNOSTIC-SOVD-CONTENT-PORT-MAPPING",
    "DDS-RPC-SERVICE-DEPLOYMENT",
    "DIAG-EVENT-DEBOUNCE-MONITOR-INTERNAL",
    "EVENT-ACCEPTANCE-DISABLED",
    "AUTO-IP--DOIP",
    "BOTTOM",
    "PROCESS-TO-MACHINE-MAPPING-SET",
    "HARDWARE-TEST-NEEDS",
    "START-FROM-BEGINNING",
    "CP-SOFTWARE-CLUSTER-TO-APPLICATION-PARTITION-MAPPING",
    "DIAGNOSTIC-REQUEST-POWERTRAIN-FREEZE-FRAME-DATA",
    "FIT-TO-TEXT",
    "IDENTIFIABLE",
    "NV-BLOCK-NEEDS",
    "SYSTEM-DESIGN-TIME",
    "SIGNAL-BASED-SERVICE-INTERFACE-DEPLOYMENT",
    "DDS-SERVICE-INTERFACE-DEPLOYMENT",
    "ANY-STANDARDIZED",
    "BSW-SYNCHRONOUS-SERVER-CALL-POINT",
    "LOGICAL-OR",
    "ACTIVATION-UNICAST",
    "BOOLEAN",
    "FILE",
    "ET",
    "COMPOSITION-R-PORT-TO-EXECUTABLE-R-PORT-MAPPING",
    "SPECIFICATION-DOCUMENT-SCOPE",
    "BULK-NV-DATA-DESCRIPTOR",
    "STATE-MANAGEMENT-REQUEST-INTERFACE",
    "ACTION-ITEM",
    "DIAGNOSTIC-DATA-ELEMENT",
    "STATE-MANAGEMENT-STATE-REQUEST",
    "USES-LOGGING",
    "DLT-MESSAGE",
    "DIAGNOSTIC-SOVD-LOCK",
    "EDGE-NODE",
    "PORT-PROTOTYPE-BLUEPRINT",
    "PORT-INTERFACE-DEFINITION",
    "DIAGNOSTIC-DEM-PROVIDED-DATA-MAPPING",
    "COM-MANAGER",
    "PROCESSOR",
    "VERTEX-OF-TARGET-CONTAINER",
    "DIAGNOSTIC-INPUT-OUTPUT-CONTROL-INTERFACE",
    "SEC-OC-JOB-REQUIREMENT",
    "NO-ACK",
    "DIAGNOSTIC-RESPONSE-ON-EVENT-NEEDS",
    "SWITCH-STREAM-FILTER-ENTRY",
    "KM",
    "SECURITY-EVENT-CONTEXT-DATA-DEFINITION",
    "ETHERNET-FRAME",
    "DIAGNOSTIC-SOVD-RECORD-CONTENT-ELEMENT",
    "DIAGNOSTIC-SOVD-AUTHORIZATION-PORT-MAPPING",
    "BSW-INTERNAL-TRIGGERING-POINT",
    "ARTIFACT-CHECKSUM",
    "DESCENDANT",
    "DIAGNOSTIC-PROOF-OF-OWNERSHIP",
    "PERSISTENCY-PORT-PROTOTYPE-TO-KEY-VALUE-DATABASE-MAPPING",
    "DIAGNOSTIC-SECURE-CODING-MAPPING",
    "COMPOSITION-P-PORT-TO-EXECUTABLE-P-PORT-MAPPING",
    "ECUC-DEFINITION-ELEMENT",
    "COLOR-AWARE",
    "URI-DESCRIPTION",
    "NETWORK-MANAGEMENT-PORT-INTERFACE",
    "IEEE-1722-RAW-DATA-STREAM-CONSUMER-MAPPING",
    "ONE-EVERY-N",
    "GLOBAL-SUPERVISION-NEEDS",
    "GETTER",
    "ECUC-SYMBOLIC-NAME-REFERENCE-DEF",
    "SECURITY-EVENT-CONTEXT-PROPS",
    "EID-USE-MAC",
    "APMC-CONTAINER-VALUE",
    "96-KHZ",
    "DIAGNOSTIC-DATA-IDENTIFIER-SET",
    "SW-SERVICE-ARG",
    "REPETITIVE-EOC",
    "J-1939-PROTECTED-I-PDU",
    "RPT-PROFILE",
    "IDSM-PROPERTIES",
    "DIAGNOSTIC-FUNCTION-IDENTIFIER-INHIBIT",
    "REF-NONE",
    "100",
    "AM",
    "SUPERVISED-ENTITY-CHECKPOINT-NEEDS",
    "INTERNAL-TRIGGERING-POINT",
    "RUNNABLE-ENTITY-ACTIVATED",
    "DIAGNOSTIC-AUTHENTICATION-PORT-MAPPING",
    "NETWORK-CONFIGURATION",
    "READ-WRITE",
    "APMC-MAC-ADDRESS-PARAM-VALUE",
    "WONT-SEND",
    "FLEXRAY-NM-NODE",
    "ABSTRACT-CAN-COMMUNICATION-CONNECTOR",
    "2500BASE-T1",
    "PC-AFFECTS-PB",
    "NO-TRANSFORMER-STATUS-FORWARDING",
    "COM-EVENT-GRANT",
    "ABSTRACT",
    "ABSTRACT-SECURITY-EVENT-FILTER",
    "MC-DATA-INSTANCE",
    "LIN-EVENT-TRIGGERED-FRAME",
    "CRYPTO-SERVICE-QUEUE",
    "MODE-SWITCH-SENDER-COM-SPEC-PROPS",
    "NO-FLOAT",
    "TD-EVENT-SWC",
    "SDG-TAILORING",
    "VENDOR",
    "ECUC-ENUMERATION-PARAM-DEF",
    "DIAGNOSTIC-SOVD-SERVICE-INSTANCE",
    "EXTERNAL-REPLACEMENT",
    "APMC-ABSTRACT-RESTRICTED-TEXTUAL-PARAM-VALUE",
    "ROOT-SW-COMPOSITION-PROTOTYPE",
    "ROUTER-ADVERTISEMENT",
    "VFB-TIMING",
    "SERVICE-INTERFACE",
    "RPT-LEVEL-1",
    "EPS",
    "DIAGNOSTIC-MEMORY-IDENTIFIER",
    "FULL-COM",
    "HU",
    "EVAP",
    "ERROR-TRACER-NEEDS",
    "PERIODIC-RATE-FAST",
    "RUNNABLE-ENTITY-GROUP",
    "ETH-TP-CONFIG",
    "DEBOUNCE-DATA",
    "DO-NOT-INCLUDE",
    "MODE-TRANSITION",
    "ECUC-ENUMERATION-LITERAL-DEF",
    "DIAG-RESPONSE",
    "DIAGNOSTIC-ROUTINE",
    "NEWLINE-IF-NECESSARY",
    "SECURITY-EVENT-CONTEXT-MAPPING",
    "UDP-NM-NODE",
    "RTE-EVENT",
    "SOFTWARE-CLUSTER-REQUIREMENT",
    "240",
    "MAC-LAYER-RAW-DATA-STREAM-INTERFACE",
    "PER-EXECUTABLE",
    "DIAGNOSTIC-EVENT-TO-ENABLE-CONDITION-GROUP-MAPPING",
    "UDP-CHECKSUM-DISABLED",
    "FDBAMCMDT",
    "ROTATE-90-CW-LIMIT-TO-TEXT",
    "CRYPTO-NEED",
    "INTERFACE-MAPPING",
    "AUTOSAR-VARIABLE-INSTANCE",
    "PHM-HEALTH-CHANNEL-RECOVERY-NOTIFICATION-INTERFACE",
    "BIDIRECTIONAL",
    "SATURATE",
    "SERVICE-INTERFACE-MAPPING",
    "NM-CONFIG",
    "TIMING-CLOCK-SYNC-ACCURACY",
    "ECUC-URI-REFERENCE-DEF",
    "LINK",
    "NON-OS-MODULE-INSTANTIATION",
    "SDG-ABSTRACT-FOREIGN-REFERENCE",
    "ICV-NOT-VERIFIED",
    "ECUC-ABSTRACT-EXTERNAL-REFERENCE-DEF",
    "GLOBAL-TIME-DOMAIN",
    "PERSISTENCY-FILE-ARRAY",
    "PHM-CHECKPOINT",
    "TTCAN-COMMUNICATION-CONNECTOR",
    "DLT-ARGUMENT",
    "SW-CALIBRATION-METHOD",
    "INTERGRITY-WITHOUT-CONFIDENTIALITY",
    "SECURE-COM-PROPS",
    "DDS-ABSTRACT-SERVICE-INSTANCE-ELEMENT-CP",
    "DIAGNOSTIC-WRITE-MEMORY-BY-ADDRESS",
    "XOR",
    "J-19394",
    "JPG",
    "DIAGNOSTIC-ROUTINE-CONTROL",
    "ATTRIBUTE-TAILORING",
    "FRAME-ETHERNET-RECEIVED-BY-IF",
    "BSW-CALLED-ENTITY",
    "WATCHDOG-ACTION-ITEM",
    "SW-MC-INTERFACE-SOURCE",
    "FPP",
    "TD-EVENT-BSW-MODULE",
    "EVALUATED-VARIANT-SET",
    "LIFE-CYCLE-STATE-DEFINITION-GROUP",
    "STATE-MANAGEMENT-NOTIFICATION-INTERFACE",
    "SECURITY-EVENT-REPORT-INSTANCE-DEFINITION",
    "DIAGNOSTIC-OPERATION-CYCLE-INTERFACE",
    "PERSISTENCY-FILE-STORAGE-INTERFACE",
    "PHM-SUPERVISION-RECOVERY-NOTIFICATION-INTERFACE",
    "1000BASE-T",
    "INTERNAL-BEHAVIOR",
    "DIAGNOSTIC-MASTER-TO-SLAVE-EVENT-MAPPING",
    "UR",
    "DIAGNOSTIC-SECURITY-ACCESS-CLASS",
    "MAC-MULTICAST-GROUP",
    "BSW-EVENT",
    "FRAME-RECEIVED-BY-IF",
    "DIAGNOSTIC-SOVD-CONTENT-ELEMENT",
    "COM-FIELD-GRANT",
    "PERSISTENCY-FILE-PROXY-INTERFACE",
    "REST-ABSTRACT-ENDPOINT",
    "GENERAL-PURPOSE-I-PDU",
    "CYCLE-REPETITION-64",
    "ABSTRACT-PROCESS-ATTRIBUTE",
    "STRICT-MONOTONOUS",
    "CLIENT-MAC-GENERATE",
    "USER-DEFINED-PHYSICAL-CHANNEL",
    "SERVICE-FIELD-DEPLOYMENT",
    "OFF",
    "TS",
    "MASTER",
    "SECURED-PDU-HEADER-16-BIT",
    "DIAGNOSTIC-ABSTRACT-DATA-IDENTIFIER-INTERFACE",
    "CAT-2",
    "OTHER",
    "FDC-THRESHOLD",
    "DIAGNOSTIC-TRANSMIT-CERTIFICATE-INTERFACE",
    "LIN-SLAVE",
    "ACTIVATION-UNICAST-AND-MULTICAST",
    "FIT-TO-PAGE",
    "ECUC-INSTANCE-REFERENCE-DEF",
    "FATAL",
    "DIAGNOSTIC-AUTH-TRANSMIT-CERTIFICATE",
    "ECUC-MODULE-DEF",
    "TDLET-ZONE-CLOCK",
    "DIAGNOSTIC-EXTERNAL-AUTHENTICATION-INTERFACE",
    "OPERATION-CALL-RECEIVED",
    "NO-DEFAULT",
    "R-PORT-PROTOTYPE",
    "IDS-MAPPING",
    "ECU-ABSTRACTION-SW-COMPONENT-TYPE",
    "PDU-TO-FRAME-MAPPING",
    "SLAVE",
    "ECU-PARTITION-TO-CORE-MAPPING",
    "AUTOSAR-OPERATION-ARGUMENT-INSTANCE",
    "SETTER",
    "TRIGGER-UNICAST",
    "YCGCO",
    "INTER-LET-ONLY",
    "SDG-ATTRIBUTE",
    "ARGUMENT-DATA-PROTOTYPE",
    "CP-SW-CLUSTER-TO-DIAG-EVENT-MAPPING",
    "STRUCTURED-REQ",
    "CRYPTO-PROVIDER-INTERFACE",
    "DIAGNOSTIC-MULTIPLE-EVENT-PORT-MAPPING",
    "TRIGGER-ACTIVATED",
    "UPLOADABLE-PACKAGE-ELEMENT",
    "SWITCH-STREAM-FILTER-RULE",
    "WONT-CALL",
    "SLAVE-ACTIVE",
    "INDICATOR-STATUS-NEEDS",
    "DIAGNOSTIC-SERVICE-CLASS",
    "CAN-BE-TERMINATED",
    "SERVICE-INTERFACE-DEPLOYMENT",
);

#[rustfmt::skip]
static STRING_OFFSETS: [u16; 2959] = [
    0, 21, 67, 85, 109, 137, 156, 169, 179, 184, 193, 205, 211, 224, 265, 278,
    312, 317, 331, 363, 377, 401, 407, 427, 449, 458, 502, 520, 547, 605, 607, 610,
    626, 661, 669, 681, 697, 722, 729, 753, 772, 787, 817, 830, 861, 877, 910, 932,
    957, 970, 1015, 1020, 1052, 1071, 1100, 1123, 1133, 1142, 1189, 1236, 1241, 1294, 1326, 1346,
    1378, 1410, 1415, 1422, 1443, 1474, 1494, 1496, 1523, 1543, 1547, 1602, 1635, 1660, 1680, 1698,
    1714, 1728, 1737, 1761, 1783, 1804, 1820, 1830, 1852, 1854, 1893, 1917, 1958, 1966, 1968, 1978,
    1988, 2002, 2010, 2028, 2053, 2060, 2102, 2113, 2126, 2155, 2200, 2228, 2248, 2259, 2288, 2317,
    2329, 2341, 2369, 2376, 2407, 2436, 2457, 2491, 2500, 2534, 2556, 2566, 2569, 2596, 2614, 2627,
    2630, 2640, 2659, 2703, 2705, 2719, 2723, 2726, 2728, 2749, 2766, 2814, 2841, 2862, 2872, 2898,
    2901, 2931, 2970, 2990, 3026, 3050, 3070, 3080, 3113, 3137, 3142, 3163, 3189, 3218, 3224, 3236,
    3272, 3275, 3281, 3316, 3333, 3350, 3376, 3378, 3398, 3400, 3410, 3424, 3433, 3459, 3491, 3515,
    3530, 3574, 3576, 3600, 3634, 3651, 3661, 3680, 3740, 3754, 3781, 3784, 3802, 3851, 3873, 3890,
    3920, 3941, 3959, 3995, 4024, 4052, 4094, 4125, 4127, 4166, 4204, 4255, 4267, 4292, 4325, 4327,
    4349, 4372, 4374, 4378, 4396, 4406, 4425, 4462, 4497, 4554, 4564, 4585, 4601, 4636, 4672, 4694,
    4710, 4714, 4745, 4751, 4767, 4787, 4809, 4831, 4869, 4893, 4926, 4943, 4960, 4962, 4982, 4998,
    5033, 5067, 5095, 5122, 5152, 5196, 5202, 5216, 5250, 5261, 5293, 5325, 5330, 5337, 5348, 5358,
    5386, 5406, 5424, 5430, 5450, 5457, 5478, 5497, 5517, 5519, 5539, 5576, 5587, 5598, 5614, 5672,
    5674, 5694, 5712, 5736, 5783, 5805, 5830, 5849, 5855, 5868, 5899, 5943, 5971, 6003, 6008, 6022,
    6032, 6055, 6057, 6082, 6102, 6104, 6120, 6151, 6181, 6215, 6239, 6257, 6270, 6293, 6300, 6350,
    6367, 6409, 6436, 6439, 6470, 6487, 6513, 6529, 6553, 6572, 6596, 6607, 6636, 6641, 6657, 6673,
    6718, 6767, 6778, 6807, 6810, 6816, 6838, 6857, 6878, 6907, 6938, 6943, 6971, 6990, 6992, 7020,
    7033, 7041, 7046, 7055, 7071, 7106, 7126, 7165, 7204, 7236, 7274, 7295, 7321, 7341, 7376, 7384,
    7415, 7443, 7460, 7515, 7530, 7579, 7592, 7603, 7660, 7675, 7681, 7708, 7756, 7794, 7825, 7828,
    7850, 7892, 7908, 7958, 7992, 8017, 8042, 8059, 8076, 8078, 8118, 8129, 8146, 8152, 8158, 8174,
    8176, 8206, 8236, 8268, 8286, 8316, 8356, 8375, 8392, 8394, 8398, 8410, 8436, 8465, 8499, 8515,
    8533, 8556, 8585, 8594, 8617, 8622, 8637, 8643, 8672, 8683, 8688, 8701, 8715, 8757, 8798, 8807,
    8827, 8840, 8844, 8874, 8901, 8923, 8972, 8975, 8977, 8985, 9011, 9023, 9043, 9051, 9073, 9088,
    9104, 9105, 9107, 9120, 9143, 9154, 9189, 9224, 9260, 9294, 9304, 9338, 9341, 9352, 9367, 9379,
    9406, 9440, 9471, 9483, 9497, 9534, 9566, 9592, 9616, 9623, 9639, 9642, 9673, 9698, 9711, 9736,
    9760, 9781, 9800, 9814, 9846, 9867, 9872, 9896, 9930, 9991, 10041, 10079, 10081, 10096, 10154, 10172,
    10181, 10212, 10253, 10258, 10278, 10288, 10315, 10358, 10378, 10397, 10405, 10415, 10455, 10484, 10486, 10509,
    10512, 10536, 10550, 10570, 10573, 10594, 10620, 10629, 10635, 10648, 10681, 10709, 10714, 10732, 10752, 10762,
    10768, 10804, 10816, 10826, 10846, 10848, 10892, 10923, 10953, 10966, 10999, 11003, 11034, 11041, 11075, 11103,
    11122, 11131, 11144, 11172, 11211, 11233, 11267, 11270, 11312, 11336, 11378, 11411, 11421, 11466, 11489, 11512,
    11541, 11544, 11554, 11556, 11579, 11594, 11609, 11664, 11675, 11716, 11746, 11787, 11814, 11848, 11865, 11906,
    11921, 11969, 11982, 12005, 12023, 12029, 12053, 12074, 12096, 12118, 12140, 12142, 12213, 12232, 12265, 12283,
    12322, 12351, 12359, 12366, 12378, 12389, 12401, 12436, 12449, 12478, 12498, 12526, 12554, 12585, 12601, 12613,
    12621, 12627, 12633, 12678, 12708, 12721, 12727, 12749, 12753, 12781, 12795, 12798, 12820, 12828, 12851, 12879,
    12917, 12921, 12923, 12931, 12947, 12971, 12979, 13021, 13027, 13049, 13067, 13077, 13082, 13089, 13098, 13110,
    13130, 13137, 13150, 13160, 13177, 13199, 13210, 13217, 13228, 13243, 13256, 13292, 13331, 13349, 13354, 13368,
    13378, 13414, 13448, 13456, 13466, 13505, 13508, 13527, 13565, 13579, 13602, 13619, 13633, 13644, 13666, 13679,
    13696, 13712, 13732, 13761, 13764, 13788, 13796, 13807, 13809, 13848, 13855, 13866, 13887, 13916, 13929, 13938,
    13964, 13989, 14055, 14079, 14107, 14122, 14130, 14148, 14151, 14168, 14180, 14182, 14202, 14224, 14261, 14288,
    14310, 14312, 14334, 14362, 14388, 14394, 14427, 14447, 14480, 14506, 14508, 14513, 14518, 14554, 14585, 14609,
    14615, 14617, 14631, 14646, 14662, 14691, 14718, 14765, 14773, 14786, 14828, 14854, 14881, 14889, 14905, 14931,
    14942, 14967, 14979, 14996, 15012, 15034, 15046, 15054, 15066, 15090, 15117, 15131, 15147, 15152, 15161, 15187,
    15198, 15223, 15234, 15241, 15272, 15286, 15290, 15296, 15329, 15335, 15383, 15385, 15409, 15425, 15442, 15444,
    15474, 15478, 15511, 15520, 15544, 15577, 15608, 15633, 15675, 15691, 15702, 15709, 15714, 15716, 15732, 15757,
    15799, 15820, 15866, 15916, 15940, 15953, 15984, 16005, 16010, 16028, 16052, 16075, 16103, 16143, 16147, 16171,
    16173, 16182, 16219, 16244, 16273, 16300, 16361, 16388, 16396, 16415, 16438, 16479, 16494, 16520, 16530, 16538,
    16544, 16571, 16589, 16617, 16655, 16678, 16707, 16728, 16760, 16799, 16828, 16830, 16840, 16852, 16887, 16897,
    16902, 16948, 16958, 16970, 16981, 17007, 17037, 17040, 17061, 17076, 17080, 17124, 17149, 17182, 17209, 17216,
    17236, 17245, 17247, 17271, 17282, 17292, 17309, 17333, 17335, 17367, 17392, 17396, 17438, 17469, 17476, 17494,
    17506, 17536, 17560, 17583, 17585, 17625, 17648, 17674, 17705, 17744, 17759, 17776, 17786, 17794, 17820, 17856,
    17858, 17864, 17905, 17938, 17969, 17976, 17981, 18010, 18028, 18033, 18040, 18062, 18082, 18083, 18099, 18121,
    18142, 18172, 18189, 18232, 18244, 18265, 18288, 18311, 18320, 18337, 18369, 18401, 18426, 18456, 18485, 18490,
    18519, 18545, 18548, 18554, 18590, 18596, 18628, 18652, 18671, 18673, 18714, 18731, 18746, 18748, 18780, 18792,
    18816, 18858, 18881, 18887, 18925, 18948, 18967, 18974, 18993, 19004, 19012, 19015, 19023, 19048, 19074, 19085,
    19100, 19144, 19155, 19180, 19217, 19222, 19263, 19291, 19318, 19350, 19361, 19397, 19422, 19455, 19483, 19487,
    19503, 19511, 19513, 19517, 19527, 19536, 19538, 19578, 19588, 19613, 19623, 19658, 19671, 19698, 19720, 19722,
    19741, 19765, 19777, 19780, 19815, 19832, 19834, 19837, 19849, 19860, 19879, 19898, 19904, 19934, 19944, 19997,
    20052, 20081, 20109, 20148, 20155, 20173, 20187, 20189, 20208, 20239, 20259, 20299, 20327, 20359, 20387, 20390,
    20397, 20410, 20441, 20477, 20504, 20511, 20544, 20554, 20598, 20624, 20631, 20647, 20675, 20698, 20721, 20753,
    20772, 20774, 20806, 20817, 20825, 20839, 20845, 20856, 20865, 20892, 20906, 20945, 20959, 20970, 20983, 21012,
    21036, 21055, 21060, 21068, 21107, 21115, 21139, 21169, 21197, 21248, 21253, 21295, 21304, 21329, 21356, 21361,
    21387, 21418, 21429, 21449, 21458, 21472, 21475, 21481, 21487, 21508, 21558, 21564, 21582, 21618, 21648, 21673,
    21680, 21709, 21735, 21767, 21790, 21799, 21816, 21830, 21853, 21876, 21883, 21885, 21920, 21952, 21955, 21966,
    21970, 21974, 21990, 22003, 22037, 22065, 22075, 22118, 22153, 22195, 22203, 22209, 22232, 22254, 22256, 22286,
    22297, 22315, 22317, 22354, 22374, 22405, 22425, 22455, 22478, 22490, 22506, 22566, 22568, 22610, 22640, 22650,
    22666, 22691, 22699, 22706, 22735, 22755, 22762, 22801, 22830, 22856, 22870, 22906, 22931, 22961, 22979, 22980,
    23008, 23014, 23046, 23068, 23073, 23105, 23108, 23112, 23140, 23148, 23177, 23202, 23226, 23243, 23272, 23274,
    23295, 23335, 23365, 23383, 23405, 23424, 23441, 23460, 23465, 23477, 23498, 23526, 23532, 23560, 23601, 23651,
    23681, 23694, 23721, 23723, 23741, 23761, 23787, 23794, 23796, 23827, 23850, 23885, 23903, 23931, 23957, 23984,
    24016, 24064, 24078, 24117, 24156, 24194, 24256, 24285, 24299, 24307, 24333, 24335, 24366, 24379, 24383, 24390,
    24408, 24422, 24469, 24521, 24553, 24560, 24572, 24586, 24622, 24637, 24688, 24736, 24745, 24765, 24795, 24823,
    24829, 24835, 24841, 24881, 24917, 24955, 24999, 25029, 25033, 25048, 25050, 25070, 25090, 25121, 25150, 25201,
    25220, 25238, 25254, 25261, 25279, 25297, 25317, 25361, 25405, 25433, 25453, 25472, 25481, 25494, 25534, 25557,
    25569, 25605, 25622, 25640, 25665, 25671, 25696, 25699, 25719, 25750, 25757, 25785, 25805, 25833, 25835, 25842,
    25865, 25886, 25894, 25920, 25922, 25943, 25967, 25973, 26012, 26013, 26034, 26059, 26090, 26107, 26134, 26157,
    26187, 26192, 26199, 26203, 26230, 26271, 26290, 26335, 26346, 26397, 26422, 26452, 26483, 26509, 26534, 26570,
    26581, 26608, 26639, 26641, 26658, 26674, 26704, 26713, 26737, 26764, 26778, 26805, 26834, 26852, 26862, 26883,
    26892, 26925, 26965, 26969, 26972, 27007, 27038, 27056, 27062, 27071, 27106, 27133, 27181, 27199, 27222, 27238,
    27247, 27249, 27258, 27286, 27305, 27307, 27324, 27366, 27391, 27394, 27402, 27412, 27476, 27479, 27501, 27509,
    27553, 27555, 27576, 27596, 27608, 27621, 27643, 27653, 27664, 27679, 27731, 27763, 27765, 27797, 27823, 27837,
    27842, 27866, 27883, 27907, 27925, 27976, 27978, 28006, 28024, 28072, 28084, 28114, 28133, 28171, 28189, 28197,
    28243, 28258, 28265, 28286, 28323, 28348, 28371, 28390, 28413, 28427, 28437, 28457, 28466, 28472, 28474, 28512,
    28540, 28542, 28550, 28585, 28605, 28631, 28653, 28661, 28690, 28703, 28727, 28760, 28774, 28778, 28801, 28803,
    28839, 28864, 28892, 28937, 28955, 28990, 28996, 29019, 29059, 29080, 29108, 29118, 29159, 29171, 29209, 29226,
    29265, 29309, 29362, 29396, 29429, 29456, 29472, 29494, 29527, 29536, 29565, 29584, 29605, 29650, 29674, 29684,
    29712, 29714, 29734, 29739, 29782, 29785, 29792, 29825, 29829, 29869, 29880, 29895, 29912, 29951, 29984, 30010,
    30031, 30059, 30064, 30082, 30103, 30124, 30128, 30135, 30167, 30177, 30204, 30246, 30277, 30290, 30311, 30329,
    30341, 30354, 30379, 30395, 30410, 30426, 30453, 30484, 30515, 30522, 30540, 30546, 30560, 30586, 30599, 30601,
    30610, 30618, 30636, 30648, 30674, 30716, 30747, 30788, 30795, 30828, 30876, 30892, 30906, 30908, 30914, 30962,
    30976, 31003, 31023, 31043, 31076, 31088, 31109, 31131, 31169, 31214, 31224, 31251, 31279, 31301, 31319, 31324,
    31334, 31338, 31370, 31372, 31399, 31433, 31450, 31481, 31489, 31508, 31529, 31551, 31563, 31578, 31616, 31643,
    31667, 31701, 31714, 31716, 31718, 31749, 31753, 31760, 31776, 31799, 31831, 31839, 31873, 31890, 31920, 31945,
    31947, 31984, 32001, 32021, 32032, 32062, 32083, 32104, 32146, 32187, 32204, 32228, 32256, 32272, 32285, 32304,
    32306, 32326, 32340, 32348, 32373, 32407, 32440, 32442, 32472, 32486, 32496, 32521, 32552, 32576, 32595, 32597,
    32604, 32627, 32653, 32658, 32665, 32694, 32716, 32766, 32790, 32802, 32805, 32807, 32817, 32819, 32826, 32833,
    32853, 32873, 32898, 32911, 32942, 32964, 32988, 32997, 33024, 33046, 33068, 33095, 33109, 33142, 33168, 33185,
    33216, 33238, 33246, 33261, 33263, 33285, 33332, 33360, 33382, 33425, 33431, 33451, 33479, 33507, 33520, 33523,
    33533, 33550, 33572, 33598, 33612, 33638, 33659, 33691, 33708, 33714, 33749, 33755, 33796, 33805, 33827, 33849,
    33875, 33905, 33914, 33929, 33960, 33976, 33978, 33998, 34001, 34019, 34066, 34075, 34107, 34130, 34157, 34190,
    34224, 34254, 34256, 34268, 34299, 34324, 34342, 34362, 34370, 34382, 34401, 34421, 34455, 34469, 34502, 34516,
    34523, 34548, 34579, 34586, 34600, 34613, 34633, 34644, 34686, 34698, 34726, 34759, 34761, 34788, 34820, 34843,
    34862, 34869, 34885, 34911, 34913, 34935, 34962, 34964, 34977, 34979, 35017, 35030, 35064, 35083, 35123, 35145,
    35165, 35184, 35212, 35217, 35250, 35264, 35290, 35311, 35349, 35356, 35395, 35397, 35402, 35416, 35444, 35449,
    35463, 35498, 35518, 35558, 35600, 35610, 35631, 35633, 35641, 35646, 35648, 35673, 35701, 35723, 35757, 35769,
    35786, 35792, 35806, 35812, 35851, 35876, 35905, 35918, 35948, 35975, 36014, 36037, 36058, 36071, 36079, 36081,
    36092, 36106, 36113, 36145, 36183, 36227, 36269, 36292, 36332, 36348, 36361, 36371, 36385, 36392, 36406, 36442,
    36456, 36499, 36511, 36549, 36551, 36600, 36615, 36617, 36642, 36674, 36685, 36703, 36724, 36738, 36773, 36778,
    36825, 36846, 36851, 36882, 36894, 36918, 36937, 36962, 36991, 37033, 37056, 37079, 37114, 37144, 37167, 37176,
    37201, 37232, 37242, 37255, 37292, 37302, 37304, 37331, 37368, 37392, 37408, 37419, 37423, 37450, 37479, 37495,
    37508, 37529, 37538, 37582, 37624, 37649, 37656, 37674, 37687, 37702, 37732, 37767, 37772, 37810, 37840, 37849,
    37854, 37887, 37905, 37942, 37966, 37978, 38015, 38057, 38078, 38090, 38107, 38134, 38152, 38177, 38179, 38182,
    38223, 38233, 38265, 38294, 38315, 38339, 38353, 38374, 38382, 38418, 38444, 38470, 38493, 38510, 38512, 38537,
    38542, 38571, 38608, 38631, 38644, 38648, 38658, 38677, 38727, 38739, 38781, 38812, 38824, 38826, 38859, 38895,
    38905, 38927, 38954, 38972, 38995, 39012, 39043, 39075, 39088, 39105, 39120, 39122, 39140, 39159, 39178, 39217,
    39240, 39265, 39281, 39313, 39317, 39344, 39346, 39354, 39373, 39377, 39383, 39404, 39422, 39450, 39465, 39473,
    39480, 39491, 39521, 39528, 39530, 39548, 39568, 39592, 39606, 39618, 39634, 39643, 39658, 39707, 39718, 39750,
    39762, 39786, 39830, 39862, 39875, 39904, 39922, 39961, 39997, 40002, 40012, 40029, 40035, 40044, 40051, 40059,
    40093, 40105, 40116, 40132, 40136, 40152, 40176, 40191, 40198, 40211, 40240, 40253, 40296, 40326, 40338, 40346,
    40375, 40392, 40408, 40479, 40494, 40496, 40508, 40549, 40553, 40559, 40590, 40621, 40670, 40672, 40692, 40723,
    40731, 40733, 40742, 40758, 40772, 40775, 40778, 40819, 40833, 40844, 40881, 40928, 40960, 40984, 40994, 41025,
    41063, 41074, 41076, 41105, 41120, 41135, 41151, 41160, 41161, 41178, 41198, 41224, 41242, 41280, 41314, 41323,
    41346, 41378, 41389, 41415, 41455, 41481, 41513, 41525, 41551, 41598, 41628, 41653, 41660, 41694, 41713, 41724,
    41746, 41771, 41775, 41810, 41819, 41849, 41870, 41895, 41935, 41957, 42006, 42027, 42051, 42060, 42062, 42106,
    42144, 42178, 42222, 42238, 42253, 42262, 42286, 42313, 42332, 42357, 42384, 42397, 42406, 42423, 42447, 42467,
    42488, 42492, 42531, 42541, 42562, 42564, 42582, 42592, 42597, 42622, 42642, 42647, 42663, 42695, 42728, 42763,
    42790, 42801, 42803, 42819, 42857, 42864, 42898, 42912, 42941, 42954, 42966, 42970, 43017, 43047, 43073, 43096,
    43122, 43125, 43164, 43201, 43238, 43250, 43252, 43278, 43300, 43323, 43345, 43349, 43364, 43389, 43415, 43423,
    43454, 43481, 43510, 43532, 43545, 43547, 43555, 43557, 43578, 43607, 43639, 43660, 43672, 43675, 43700, 43729,
    43743, 43796, 43813, 43835, 43864, 43913, 43928, 43953, 43966, 43976, 44019, 44035, 44063, 44081, 44087, 44106,
    44148, 44168, 44186, 44194, 44213, 44279, 44299, 44310, 44330, 44360, 44390, 44408, 44437, 44467, 44497, 44518,
    44548, 44560, 44581, 44614, 44637, 44649, 44662, 44675, 44715, 44734, 44736, 44762, 44771, 44798, 44818, 44835,
    44863, 44896, 44921, 44970, 44975, 44985, 45015, 45054, 45082, 45113, 45137, 45156, 45206, 45229, 45242, 45250,
    45272, 45306, 45335, 45363, 45373, 45406, 45438, 45464, 45492, 45527, 45554, 45569, 45577, 45609, 45639, 45658,
    45669, 45705, 45733, 45735, 45777, 45789, 45799, 45812, 45822, 45855, 45903, 45921, 45926, 45940, 45965, 45986,
    46014, 46027, 46032, 46064, 46085, 46099, 46129, 46181, 46200, 46240, 46267, 46291, 46317, 46334, 46355, 46368,
    46392, 46411, 46435, 46449, 46463, 46493, 46527, 46561, 46591, 46611, 46645, 46665, 46676, 46695, 46724, 46767,
    46779, 46828, 46854, 46873, 46880, 46908, 46916, 46966, 46986, 46988, 47004, 47031, 47067, 47074, 47098, 47143,
    47154, 47175, 47216, 47259, 47269, 47290, 47341, 47359, 47375, 47391, 47427, 47447, 47450, 47460, 47466, 47472,
    47504, 47542, 47545, 47566, 47580, 47586, 47609, 47628, 47647, 47673, 47675, 47690, 47699, 47729, 47731, 47759,
    47798, 47831, 47860, 47887, 47896, 47906, 47929, 47963, 47988, 48006, 48008, 48031, 48061, 48064, 48075, 48107,
    48113, 48127, 48154, 48161, 48172, 48185, 48215, 48227, 48246, 48275, 48305, 48332, 48350, 48369, 48380, 48415,
    48417, 48433, 48444, 48480, 48525, 48581, 48606, 48624, 48659, 48671, 48685, 48722, 48744, 48775, 48792, 48794,
    48821, 48851, 48884, 48894, 48927, 48948, 48960, 48962, 48991, 49002, 49055, 49067, 49080, 49088, 49112, 49133,
    49164, 49184, 49210, 49241, 49270, 49301, 49325, 49337, 49340, 49354, 49380, 49391, 49406, 49409, 49450, 49452,
    49458, 49490, 49519, 49549, 49592, 49606, 49618, 49659, 49688, 49707, 49715, 49719, 49725, 49743, 49757, 49763,
    49776, 49805, 49808, 49810, 49816, 49851, 49877, 49918, 49932, 49951, 49953, 49977, 49990, 50017, 50042, 50044,
    50083, 50091, 50128, 50160, 50180, 50194, 50220, 50231, 50282, 50320, 50361, 50379, 50390, 50419, 50424, 50463,
    50478, 50495, 50498, 50505, 50532, 50539, 50574, 50614, 50655, 50666, 50710, 50771, 50778, 50813, 50838, 50874,
    50906, 50946, 50975, 50998, 51021, 51024, 51056, 51061, 51063, 51073, 51088, 51108, 51116, 51177, 51184, 51230,
    51250, 51269, 51304, 51318, 51326, 51345, 51349, 51376, 51410, 51421, 51432, 51472, 51479, 51509, 51526, 51543,
    51560, 51575, 51589, 51602, 51626, 51655, 51687, 51696, 51701, 51730, 51759, 51762, 51768, 51773, 51795, 51820,
    51831, 51833, 51886, 51899, 51921, 51923, 51954, 51995, 52027, 52043, 52068, 52104, 52118, 52124, 52151, 52169,
    52201, 52214, 52237, 52285, 52331, 52363, 52380, 52382, 52392, 52400, 52425, 52436, 52459, 52494, 52520, 52531,
    52534, 52537, 52550, 52607, 52620, 52645, 52650, 52668, 52713, 52732, 52742, 52765, 52825, 52859, 52866, 52888,
    52902, 52925, 52940, 52954, 52972, 52975, 52986, 52995, 53004, 53027, 53044, 53063, 53078, 53082, 53100, 53130,
    53155, 53174, 53179, 53197, 53219, 53245, 53255, 53263, 53283, 53285, 53287, 53332, 53372, 53382, 53393, 53399,
    53424, 53432, 53447, 53491, 53516, 53528, 53551, 53574, 53598, 53619, 53629, 53672, 53683, 53713, 53715, 53757,
    53778, 53780, 53803, 53827, 53833, 53854, 53890, 53918, 53965, 53967, 53998, 54016, 54060, 54074, 54095, 54112,
    54118, 54158, 54170, 54187, 54208, 54223, 54232, 54238, 54240, 54282, 54298, 54334, 54351, 54355, 54384, 54408,
    54416, 54453, 54488, 54492, 54510, 54540, 54571, 54589, 54596, 54613, 54651, 54684, 54715, 54719, 54729, 54738,
    54785, 54791, 54805, 54807, 54829, 54886, 54891, 54916, 54918, 54930, 54954, 54983, 55021, 55045, 55065, 55071,
    55100, 55116, 55124, 55126, 55150, 55179, 55209, 55235, 55237, 55256, 55262, 55312, 55323, 55329, 55335, 55372,
    55421, 55451, 55475, 55477, 55532, 55541, 55591, 55593, 55618, 55639, 55685, 55704, 55724, 55757, 55781, 55813,
    55856, 55890, 55892, 55907, 55943, 55954, 55991, 56027, 56029, 56038, 56062, 56078, 56133, 56162, 56204, 56232,
    56262, 56307, 56309, 56322, 56329, 56370, 56390, 56421, 56438, 56461, 56471, 56498, 56507, 56521, 56550, 56555,
    56576, 56589, 56591, 56605, 56607, 56634, 56670, 56696, 56732, 56757, 56770, 56776, 56806, 56825, 56845, 56897,
    56944, 56955, 56967, 56981, 56999, 57040, 57072, 57088, 57121, 57131, 57149, 57156, 57160, 57162, 57209, 57237,
    57260, 57294, 57305, 57328, 57358, 57370, 57381, 57401, 57410, 57434, 57459, 57495, 57506, 57515, 57541, 57582,
    57604, 57610, 57644, 57670, 57672, 57710, 57724, 57762, 57804, 57833, 57850, 57860, 57889, 57945, 57977, 58024,
    58047, 58058, 58073, 58106, 58148, 58159, 58183, 58189, 58221, 58249, 58260, 58280, 58286, 58316, 58330, 58344,
    58366, 58377, 58392, 58430, 58438, 58441, 58443, 58477, 58502, 58527, 58565, 58586, 58596, 58624, 58633, 58648,
    58684, 58695, 58708, 58740, 58755, 58763, 58793, 58809, 58834, 58854, 58887, 58895, 58907, 58920, 58926, 58952,
    58984, 59004, 59048, 59077, 59097, 59107, 59124, 59135, 59138, 59166, 59174, 59176, 59180, 59198, 59216, 59237,
    59250, 59263, 59277, 59292, 59320, 59333, 59351, 59371, 59401, 59412, 59421, 59449, 59452, 59487, 59501, 59551,
    59572, 59581, 59607, 59618, 59635, 59660, 59710, 59723, 59731, 59756, 59765, 59791, 59813, 59817, 59844, 59874,
    59890, 59926, 59944, 59966, 59980, 60009, 60021, 60042, 60076, 60092, 60132, 60166, 60169, 60176, 60179, 60205,
    60224, 60253, 60270, 60290, 60312, 60315, 60334, 60355, 60388, 60427, 60468, 60504, 60538, 60585, 60595, 60612,
    60652, 60654, 60686, 60705, 60714, 60734, 60765, 60780, 60812, 60834, 60855, 60874, 60900, 60917, 60936, 60965,
    60989, 60992, 60994, 61000, 61025, 61070, 61075, 61080, 61093, 61134, 61143, 61175, 61186, 61213, 61218, 61254,
    61269, 61285, 61329, 61352, 61362, 61378, 61389, 61422, 61442, 61447, 61476, 61511, 61517, 61532, 61537, 61551,
    61564, 61587, 61622, 61636, 61661, 61699, 61716, 61742, 61767, 61776, 61788, 61810, 61834, 61851, 61879,
];

impl EnumItem {
    /// derive an enum entry from an input string using a perfect hash function
    ///
    /// # Errors
    ///
    /// [`ParseEnumItemError`]: The input string did not match the name of any enum item
    pub fn from_bytes(input: &[u8]) -> Result<Self, ParseEnumItemError> {
        #[rustfmt::skip]
        static DISPLACEMENTS: [(u16, u16); 592] = [(0, 4), (0, 192), (0, 0), (0, 14), (0, 22), (0, 94), (0, 1169), (0, 1), (0, 512), (0, 1084), (0, 1), (0, 1083), (0, 710), (0, 13), (0, 910), (0, 104), (0, 310), (0, 42), (0, 97), (0, 18), (0, 85), (0, 3), (0, 271), (0, 0), (0, 3), (0, 99), (0, 43), (0, 1096), (0, 30), (0, 6), (0, 11), (0, 0), (0, 1083), (0, 35), (0, 1760), (0, 212), (0, 41), (0, 86), (0, 105), (0, 0), (0, 11), (0, 1893), (0, 148), (0, 31), (0, 21), (0, 27), (0, 6), (0, 1), (0, 1029), (0, 54), (0, 17), (0, 310), (0, 16), (0, 29), (0, 44), (0, 917), (0, 942), (0, 4), (0, 92), (0, 9), (0, 9), (0, 2), (0, 0), (0, 16), (0, 799), (0, 79), (0, 171), (0, 0), (0, 56), (0, 56), (0, 152), (0, 7), (1, 146), (0, 0), (0, 0), (0, 1), (0, 0), (0, 1724), (0, 816), (0, 411), (0, 172), (0, 575), (0, 1980), (0, 22), (0, 160), (1, 6), (0, 0), (0, 20), (0, 433), (0, 3), (0, 342), (1, 1), (0, 831), (0, 1754), (0, 17), (0, 0), (0, 273), (0, 213), (0, 8), (0, 29), (0, 666), (0, 115), (0, 4), (0, 1366), (0, 2), (0, 75), (0, 854), (0, 62), (0, 1), (0, 53), (0, 455), (0, 1), (0, 126), (0, 5), (0, 83), (0, 708), (0, 2), (1, 803), (0, 113), (0, 11), (0, 96), (0, 8), (0, 394), (0, 247), (0, 2), (0, 3), (0, 265), (0, 127), (0, 187), (0, 33), (0, 355), (0, 15), (0, 778), (0, 1039), (0, 67), (0, 8), (0, 1), (0, 326), (0, 209), (0, 49), (0, 28), (0, 28), (0, 2397), (0, 0), (0, 556), (0, 30), (0, 46), (0, 153), (0, 963), (0, 5), (0, 493), (0, 6), (0, 72), (0, 18), (0, 206), (0, 12), (0, 888), (0, 23), (0, 2), (0, 655), (0, 1), (0, 217), (0, 924), (0, 148), (0, 5), (0, 19), (0, 0), (0, 84), (0, 2184), (0, 8), (0, 19), (0, 91), (0, 2), (0, 5), (0, 97), (0, 31), (0, 226), (1, 8), (0, 167), (0, 63), (0, 41), (0, 592), (0, 187), (0, 43), (0, 1), (0, 39), (0, 3), (0, 726), (0, 311), (0, 10), (0, 200), (0, 1945), (0, 1), (0, 28), (0, 251), (0, 118), (0, 833), (0, 57), (0, 355), (0, 14), (0, 48), (0, 44), (0, 60), (0, 6), (0, 74), (0, 9), (0, 10), (1, 186), (0, 487), (0, 63), (0, 1325), (0, 263), (1, 1), (0, 167), (0, 6), (0, 546), (0, 476), (0, 4), (0, 5), (0, 349), (0, 371), (0, 615), (0, 0), (0, 264), (0, 608), (0, 643), (0, 286), (0, 3), (0, 3), (0, 137), (0, 8), (0, 0), (0, 14), (0, 5), (0, 2248), (0, 442), (0, 504), (0, 50), (0, 389), (0, 1194), (0, 4), (0, 1754), (0, 759), (0, 2), (0, 1112), (0, 56), (0, 1), (0, 2430), (0, 683), (0, 140), (0, 0), (0, 2), (0, 517), (0, 65), (0, 9), (0, 27), (0, 0), (0, 3), (1, 652), (0, 1266), (0, 384), (0, 410), (0, 37), (0, 1252), (0, 1), (0, 771), (0, 2076), (0, 1620), (0, 68), (0, 13), (0, 1010), (0, 20), (0, 417), (0, 222), (0, 0), (1, 2174), (0, 417), (0, 2593), (0, 14), (0, 209), (0, 0), (0, 1695), (0, 21), (0, 17), (0, 1824), (0, 1971), (0, 575), (0, 17), (0, 224), (1, 711), (0, 111), (0, 123), (0, 14), (0, 703), (0, 82), (0, 54), (0, 3), (0, 2723), (0, 677), (0, 572), (1, 2804), (0, 55), (0, 35), (0, 1305), (0, 8), (0, 79), (0, 600), (0, 147), (0, 11), (0, 230), (0, 19), (0, 4), (0, 43), (0, 2244), (0, 1), (1, 180), (0, 535), (0, 776), (0, 128), (0, 0), (0, 8), (0, 187), (0, 2837), (0, 1139), (0, 6), (0, 1128), (0, 252), (0, 775), (0, 1830), (0, 5), (0, 2889), (0, 60), (0, 11), (0, 1343), (0, 36), (0, 163), (0, 7), (0, 92), (1, 833), (0, 526), (0, 3), (0, 15), (0, 6), (0, 385), (0, 18), (2, 2132), (0, 158), (0, 369), (0, 3), (0, 37), (0, 1509), (0, 2030), (0, 20), (0, 11), (0, 16), (0, 151), (0, 169), (0, 2), (0, 5), (1, 1730), (0, 2), (0, 30), (1, 255), (0, 178), (0, 14), (0, 210), (0, 512), (0, 505), (0, 937), (0, 7), (0, 762), (0, 5), (0, 456), (0, 51), (1, 212), (0, 1096), (0, 54), (0, 126), (0, 15), (0, 27), (0, 131), (0, 323), (1, 1217), (0, 44), (0, 409), (0, 6), (0, 10), (0, 890), (0, 5), (0, 2752), (1, 2621), (0, 256), (0, 1587), (0, 19), (0, 587), (0, 58), (0, 0), (0, 0), (0, 56), (0, 242), (0, 202), (0, 0), (0, 1489), (0, 49), (0, 0), (0, 541), (0, 3), (0, 51), (0, 110), (0, 58), (0, 592), (0, 837), (0, 858), (0, 4), (0, 682), (0, 36), (0, 658), (0, 2289), (0, 91), (0, 2), (0, 750), (0, 1), (0, 48), (2, 2604), (0, 35), (0, 1477), (0, 5), (0, 1341), (0, 214), (2, 1698), (0, 25), (0, 376), (0, 2376), (1, 91), (0, 0), (0, 191), (0, 263), (0, 7), (0, 833), (0, 1), (0, 1), (0, 205), (0, 225), (0, 1853), (0, 1123), (0, 108), (0, 2643), (0, 1061), (0, 763), (0, 427), (0, 23), (0, 182), (0, 9), (0, 95), (0, 176), (0, 1226), (0, 227), (0, 201), (0, 1863), (0, 1866), (0, 531), (1, 185), (0, 54), (0, 287), (1, 631), (0, 52), (6, 124), (1, 2885), (2, 713), (1, 2301), (0, 13), (0, 9), (0, 1378), (0, 1), (0, 69), (0, 1121), (0, 1467), (0, 1970), (0, 0), (0, 1247), (0, 102), (0, 0), (0, 2), (0, 189), (0, 283), (0, 8), (0, 35), (0, 24), (0, 384), (0, 22), (1, 2771), (1, 98), (0, 1482), (0, 63), (0, 196), (0, 17), (0, 189), (0, 2062), (0, 0), (0, 146), (0, 1941), (0, 0), (0, 10), (2, 1674), (0, 1497), (0, 337), (0, 1489), (4, 1052), (0, 573), (0, 827), (0, 489), (0, 0), (0, 51), (0, 341), (1, 2368), (0, 1562), (0, 104), (0, 2), (0, 42), (0, 143), (0, 1208), (1, 2037), (0, 1099), (0, 160), (0, 106), (0, 91), (0, 34), (0, 381), (0, 147), (0, 15), (0, 7), (0, 0), (4, 717), (0, 3), (1, 1000), (0, 8), (0, 60), (0, 192), (0, 9), (0, 232), (1, 1096), (0, 377), (0, 14), (0, 3), (0, 0), (0, 0), (3, 383), (0, 241), (0, 245), (0, 41), (0, 4), (0, 1), (0, 1), (2, 2918), (0, 271), (1, 205), (0, 50), (0, 350), (0, 14), (0, 0), (0, 0), (1, 149), (0, 173), (0, 7), (0, 401), (0, 0), (3, 302), (1, 402), (0, 0), (0, 1088), (0, 7), (2, 1655), (0, 75), (0, 2908), (0, 35), (0, 889), (0, 278), (0, 125), (7, 1999), (1, 2533), (0, 281), (0, 0), (0, 1082), (0, 32), (0, 1), (0, 211), (0, 1379), (0, 1), (0, 95), (0, 4), (0, 569), (0, 4)];

        let (g, f1, f2) = hashfunc(input);
        let (d1, d2) = DISPLACEMENTS[(g % 592) as usize];
        let item_idx = u32::from(d2)
            .wrapping_add(f1.wrapping_mul(u32::from(d1)))
            .wrapping_add(f2) as usize
            % 2958;
        if Self::name_bytes(item_idx) != input {
            return Err(ParseEnumItemError);
        }
        Ok(unsafe { core::mem::transmute::<u16, Self>(item_idx as u16) })
    }

    fn name_bytes(item_idx: usize) -> &'static [u8] {
        let start = STRING_OFFSETS[item_idx] as usize;
        let end = STRING_OFFSETS[item_idx + 1] as usize;
        &STRING_DATA.as_bytes()[start..end]
    }

    /// get the str corresponding to an item
    ///
    /// The returned &str has static lifetime, becasue it is a reference to an entry in a list of constants
    #[must_use]
    pub fn to_str(&self) -> &'static str {
        // all names are ASCII, so every offset is a char boundary
        let start = STRING_OFFSETS[*self as usize] as usize;
        let end = STRING_OFFSETS[*self as usize + 1] as usize;
        &STRING_DATA[start..end]
    }
}

impl core::str::FromStr for EnumItem {
    type Err = ParseEnumItemError;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::from_bytes(input.as_bytes())
    }
}

impl core::fmt::Debug for EnumItem {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.to_str())
    }
}

impl core::fmt::Display for EnumItem {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.to_str())
    }
}
